# Needed from the owner

What only the owner can provide. The work around each item is built and tested with a stand-in.

| Since | What is needed | For | Stand-in used meanwhile |
| --- | --- | --- | --- |
| 2026-11-20 | Create the owner account of the demo at ortus.cc: on the VM run `sudo -u ortus ORTUS_CONFIG=/etc/ortus/ortus.toml /usr/local/bin/ortus setup-link` and open the link it prints | Administering the demo | Nobody owns it yet; visitors can sign up |
| 2026-11-20 | Keep a copy of the demo's secrets key somewhere safe: `sudo cat /var/lib/ortus/secrets.key` on the VM (it seals the stored secrets; backups never carry it, so a restore needs it) | Restoring the demo from a backup | The key lives only on the VM |
| 2026-11-20 | Native speakers to check the Polish, Ukrainian, German, French and Arabic text | Every screen | Translations written by the build agent |
| 2026-11-21 | A Google Play developer account with an upload key (secrets ORTUS_UPLOAD_KEYSTORE_B64, ORTUS_UPLOAD_KEY_PASSWORD, PLAY_SERVICE_ACCOUNT_JSON in ortus-android) — the Apple side is done (TestFlight uploads work since 2026-11-21) | Play internal testing builds of the Android app | CI builds and tests the Android app in the emulator; no Play build |
| 2026-11-20 | A SIP trunk (a provider account and a phone number) for joining calls by phone | The "Phone dial-in" tile of the call board | Calls in the browser only; the tile is not shown |
| 2026-12-02 | Hosted Ortus, Stripe sandbox (no money): in HiTop's Stripe account, a product "Ortus Team" (tax code SaaS business use) with prices under the lookup keys `ortus_team_yearly` (€60 a seat a year) and `ortus_team_monthly` (€6 a seat a month), a product "Ortus storage" with the price `ortus_storage_50gb_monthly` (€5 a month per 50 GB), a restricted key, and a webhook endpoint for `https://app.ortus.cc/api/v1/hosted/billing/stripe` | The whole sign-up, buy and cancel flow in test mode | A fake Stripe in tests |
| 2026-12-02 | Hosted Ortus, the mail relay: choose and open one (Scaleway Transactional Email proposed, pay as you go; comparison in the design doc) | Mail from workspaces to the outside | Direct delivery; relay tested against a local server |
| 2026-12-02 | Hosted Ortus, review the legal drafts (terms, privacy, DPA, subprocessors, refunds, imprint) and fill in the contact and postal address | Opening sign-up | Drafts only, not published |
| 2026-12-02 | Hosted Ortus, the go-ahead to run hosted mode on the VM (a certificate for `*.ortus.cc`, the front at app.ortus.cc), then to open public sign-up and show prices | Launch | The demo stays one installation; sign-up and prices are off |
| 2026-12-04 | Next UI: whether Ortus gets an assistant ("Ask Ortus" over mail, chat, files and calendar), and if so which model and where it runs (none, a self-hosted open model on the installation, an EU provider), and what it may read | An assistant screen and AI suggestions in the command bar | The command bar suggests from rules over the person's own data; no assistant |
| 2026-12-04 | Next UI: guests (people outside the organisation in rooms, calls and shared folders without an account): whether, and how they get in (a link, an email code) | Guest badges and "let in" on the chat, call, people and share boards | Partner organisations' people only; no guest badges |
| 2026-12-04 | Next UI: presence (online, away, in a call) shown to colleagues: whether, and who sees it | "5 people online" and status dots on the command bar, chat and people boards | No presence shown |
| 2026-12-04 | Next UI: end-to-end encrypted calls (SFrame) and recording calls to Drive: which first (they conflict) | The call board's "End-to-end encrypted" badge and record button | Calls encrypted in transit; no recording |
| 2026-12-04 | Next UI: signed or encrypted mail: S/MIME, OpenPGP, or neither | The compose and inbox boards' sign/encrypt and "signed" badges | Only the verified-sender (DMARC) mark |
| 2026-12-04 | Next UI: background blur in calls needs a segmentation model bundled with the app (MediaPipe selfie segmentation is Apache-2.0, about 250 KB, runs in the browser): yes or no | The call lobby's "Blur my background" | No blur option shown |
| 2026-12-04 | Next UI: shared team or project calendars and an organisation-wide leave calendar (the week board shows them): whether, and who may add to them | Calendar week board | Each person's own calendars only |
| 2026-12-04 | Next UI: "Email me a sign-in link" on the sign-in board: allow one-time sign-in links by mail (weaker than passkeys; a policy switch, off by default?) | Sign-in board | Passkey, password with code, recovery code |

## Done

| Date | What |
| --- | --- |
| 2026-11-20 | DNS for ortus.cc: A records for `ortus.cc` and `*.ortus.cc` to the demo server, DNS only; resolving |
| 2026-11-20 | Mail DNS for ortus.cc: SPF, DKIM (selector `mail`) and DMARC; resolving, DKIM matches the key on the demo server |
