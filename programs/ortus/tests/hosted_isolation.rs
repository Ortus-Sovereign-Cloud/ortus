//! Hosted Ortus, every operation of the API: an owner's session of one
//! workspace sent to another workspace's address is refused by every
//! operation that needs a session, and a host that names no workspace
//! answers nothing. Generated from the routes, so a new operation is
//! covered the day it is added.

use std::sync::Arc;

use ortus_core::api::Method;
use ortus_core::auth::accounts::Role;
use ortus_core::auth::Access;
use ortus_core::config::Config;
use ortus_core::hosted::{HostedApp, Settings, Workspaces};
use ortus_core::instance::testing_auth::signed_in;
use rust_web_server::test_client::TestClient;

#[test]
fn every_operation_refuses_another_workspaces_session() {
    let root = std::env::temp_dir().join(format!(
        "ortus-hosted-isolation-{}",
        ortus_core::auth::random_hex(6)
    ));
    let dir = root.to_string_lossy().to_string();
    let base = Config::load(None, &|name| match name {
        "ORTUS_DATA_DIR" => Some(dir.clone()),
        "ORTUS_APPS_OFF" => Some("none".into()),
        _ => None,
    })
    .unwrap();
    let settings = Settings {
        root: root.clone(),
        domain: "ortus.test".into(),
        scheme: "http".into(),
    };
    let rt = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .unwrap();
    let apps = ortus::apps();
    let mut routes = ortus_core::api::routes();
    for app in &apps {
        routes.extend(app.routes());
    }
    let workspaces = rt.block_on(Workspaces::new(base, settings, apps)).unwrap();
    let (_, alpha) = rt.block_on(workspaces.create("alpha", 0)).unwrap();
    let (_, beta) = rt.block_on(workspaces.create("beta", 0)).unwrap();
    let token = signed_in(&alpha, "olena@alpha.ortus.test", Role::Owner);
    signed_in(&beta, "olena@beta.ortus.test", Role::Owner);
    let client = TestClient::new(HostedApp::new(Arc::clone(&workspaces)));

    let call = |method: Method, path: &str, host: &str| {
        let request = match method {
            Method::Get => client.get(path),
            Method::Post => client.post(path),
            Method::Put => client.put(path),
            Method::Patch => client.patch(path),
            Method::Delete => client.delete(path),
        };
        request
            .header("Host", host)
            .header("Cookie", &format!("ortus={token}"))
            .header("Authorization", &format!("Bearer {token}"))
            .header("X-Requested-With", "ortus")
            .header("Content-Type", "application/json")
            .body_text("{}")
            .send()
    };

    // The session is real: in its own workspace it is someone.
    assert_eq!(
        200,
        call(Method::Get, "/api/v1/me", "alpha.ortus.test").status()
    );

    let mut checked = 0;
    let mut leaks = Vec::new();
    for route in &routes {
        // Every `{param}` as a plain value: the operation must refuse before
        // it looks anything up.
        let path = format!("/api/v1{}", route.path)
            .split('/')
            .map(|part| {
                if part.starts_with(':') || part.starts_with('{') {
                    "x"
                } else {
                    part
                }
            })
            .collect::<Vec<_>>()
            .join("/");
        let label = format!("{:?} {path} ({})", route.method, route.id);
        let nowhere = call(route.method, &path, "evil.example");
        if nowhere.status() != 404 {
            leaks.push(format!(
                "{label}: {} on a host that names no workspace",
                nowhere.status()
            ));
        }
        if route.access == Access::Public {
            continue;
        }
        let elsewhere = call(route.method, &path, "beta.ortus.test");
        let status = elsewhere.status();
        // Operations that sign the person in themselves (an app's
        // Authorization header, a hook's token in its address) may also
        // say there is no such thing; none may succeed.
        let refused = match route.access {
            Access::Header => [401, 403, 404].contains(&status),
            _ => status == 401,
        };
        if !refused {
            leaks.push(format!(
                "{label}: {status} with alpha's session in beta: {}",
                elsewhere.body_text()
            ));
        }
        checked += 1;
    }
    assert!(
        leaks.is_empty(),
        "{} of {} operations:\n{}",
        leaks.len(),
        routes.len(),
        leaks.join("\n")
    );
    assert!(checked > 100, "only {checked} operations checked");
    drop((alpha, beta));
    std::fs::remove_dir_all(&root).ok();
}
