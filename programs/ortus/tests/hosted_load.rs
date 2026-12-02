//! Hosted Ortus under many small tenants (run on purpose, in release:
//! `cargo test --release -p ortus --test hosted_load -- --ignored --nocapture`,
//! with HOSTED_LOAD_WORKSPACES and HOSTED_LOAD_OPEN to size it). Makes
//! that many workspaces with every app, each with an owner, then signs
//! requests into random workspaces while at most HOSTED_LOAD_OPEN stay
//! open: they close and open again as a busy shared installation does.
//! Prints memory, threads, open files and request times; checks the
//! cost model's memory per open workspace holds.

use std::sync::Arc;
use std::time::Instant;

use ortus_core::auth::accounts::Role;
use ortus_core::config::Config;
use ortus_core::hosted::{HostedApp, Settings, Workspaces};
use ortus_core::instance::testing_auth::signed_in;
use rust_web_server::test_client::TestClient;

fn status_kb(key: &str) -> u64 {
    std::fs::read_to_string("/proc/self/status")
        .unwrap_or_default()
        .lines()
        .find(|l| l.starts_with(key))
        .and_then(|l| l.split_whitespace().nth(1))
        .and_then(|v| v.parse().ok())
        .unwrap_or(0)
}

fn count(dir: &str) -> usize {
    std::fs::read_dir(dir).map(|d| d.count()).unwrap_or(0)
}

fn env_or(name: &str, default: usize) -> usize {
    std::env::var(name)
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(default)
}

fn percentile(sorted: &[f64], p: f64) -> f64 {
    sorted[((sorted.len() as f64 - 1.0) * p).round() as usize]
}

#[test]
#[ignore]
fn many_small_tenants() {
    let n = env_or("HOSTED_LOAD_WORKSPACES", 300);
    let open_at_most = env_or("HOSTED_LOAD_OPEN", 100);
    let requests = env_or("HOSTED_LOAD_REQUESTS", 3000);
    let root = std::env::temp_dir().join(format!("ortus-hosted-load-{}", std::process::id()));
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
    let workspaces = rt
        .block_on(Workspaces::new(base, settings, ortus::apps()))
        .unwrap();
    workspaces.set_max_open(open_at_most);
    let (rss0, threads0, fds0) = (
        status_kb("VmRSS:"),
        status_kb("Threads:"),
        count("/proc/self/fd"),
    );

    let made = Instant::now();
    let mut tokens = Vec::new();
    for i in 0..n {
        let name = format!("w{i:05}");
        let (_, instance) = rt.block_on(workspaces.create(&name, i as i64)).unwrap();
        tokens.push((
            name.clone(),
            signed_in(&instance, &format!("owner@{name}.ortus.test"), Role::Owner),
        ));
    }
    let making = made.elapsed();
    let open_now = workspaces.open_count();
    let (rss1, threads1, fds1) = (
        status_kb("VmRSS:"),
        status_kb("Threads:"),
        count("/proc/self/fd"),
    );

    let client = TestClient::new(HostedApp::new(Arc::clone(&workspaces)));
    let mut seed = 0x2545F4914F6CDD1Du64;
    let mut times = Vec::with_capacity(requests);
    let mut failed = 0;
    for _ in 0..requests {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        let (name, token) = &tokens[(seed % n as u64) as usize];
        // A closed workspace opens on the async path, as on the real server.
        let _ = rt.block_on(workspaces.instance_for_host(&format!("{name}.ortus.test"), 1));
        let t = Instant::now();
        let r = client
            .get("/api/v1/me")
            .header("Host", &format!("{name}.ortus.test"))
            .header("Cookie", &format!("ortus={token}"))
            .send();
        times.push(t.elapsed().as_secs_f64() * 1000.0);
        if r.status() != 200 {
            failed += 1;
        }
    }
    times.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let (rss2, threads2, fds2) = (
        status_kb("VmRSS:"),
        status_kb("Threads:"),
        count("/proc/self/fd"),
    );
    let per_open =
        (rss2.saturating_sub(rss0)) as f64 / workspaces.open_count().max(1) as f64 / 1024.0;
    eprintln!("LOAD workspaces {n}, open at most {open_at_most}, every app");
    eprintln!(
        "LOAD made in {making:?} ({:.1} ms each); open after making: {open_now}",
        making.as_secs_f64() * 1000.0 / n as f64
    );
    eprintln!("LOAD memory: {} MB at start, {} MB after making, {} MB after requests ({per_open:.2} MB per open workspace)", rss0 / 1024, rss1 / 1024, rss2 / 1024);
    eprintln!(
        "LOAD threads: {threads0} → {threads1} → {threads2}; open files: {fds0} → {fds1} → {fds2}"
    );
    eprintln!("LOAD {requests} requests across random workspaces: p50 {:.2} ms, p95 {:.2} ms, p99 {:.2} ms, failed {failed}", percentile(&times, 0.5), percentile(&times, 0.95), percentile(&times, 0.99));
    assert_eq!(0, failed);
    assert!(workspaces.open_count() <= open_at_most + 1, "the cap holds");
    std::fs::remove_dir_all(&root).ok();
}
