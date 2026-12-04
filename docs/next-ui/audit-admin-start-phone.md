# Ortus Next UI audit: admin, settings, start and phone boards

Scope: 11 boards in `~/git/ORTUS-NEXT-UI-design.local/published/project/` vs ortus-core (web + server),
ortus-ios and ortus-android, as of 2026-12-04. Read-only; no builds run. Paths: `core/` = `~/git/ortus-core/`,
`web/` = `core/web/src/components/`. Sample names/numbers on the boards are mock data.

Common to all six desktop boards: 72px rail (Today, Mail, Chat, Calendar, Apps) on FirstRun; admin boards use a
left section nav. The tokens already match `core/web/src/styles.css`; the shared work is the rail/glass shell
(tranche 2 of `~/git/ORTUS-NEXT-UI-GOAL.local.md`), not per-board colours. Web i18n lives in
`core/web/src/locales/{en,pl,uk,de,fr,es,it,ar}.ts` (8 languages = `LANGUAGES`, `core/src/auth/personal.rs:36`; en.ts is
the key source; `lit-it.ts` is only Italian for the lit-material components). Every new string needs all 8.

Shared admin gap (AdminUsers + AdminBilling): the board's section nav is Overview, People and groups, Sign-in and
devices, Backups, Domains, Plan and billing, Sovereignty. Today (`web/ortus-admin.ts:28-36, 197-203`): Overview,
Users, Sign-in, Sovereignty, Backup, Integrations, Billing (hosted only), Workspaces (console), plus app sections
from `GET /admin/sections` (mail domains/migrations come from ortus-mail). Board drops Integrations and app sections
and promotes Domains: decide where they go (no feature lost).

---

### AdminUsers ("Admin: people and groups")

**Board.** Admin section nav (Overview, People and groups, Sign-in and devices, Backups, Domains, Plan and billing,
Sovereignty). Header "People and groups", "Seats used: 14 of 15", primary "Invite people". A bulk-action bar
("2 selected": Add to group, Change role, Require 2-step, Suspend). Table with a checkbox column: Name+address,
Role (Owner/Admin/Member/"Guest · 1 room"), 2-step (Passkey / Authenticator / Not set up), Last active
(Now, 12 min ago, Today, Yesterday), Seat (Team/Free). Footnote: guests take no seat; suspending keeps data.
Right panel "Groups" with member counts and "New group".

**Today.** `web/ortus-admin-users.ts` (810 lines), route `/admin/users`, nav in `web/ortus-admin.ts:28-36`.
Server `core/src/auth/admin_users.rs:1150-1161`: `GET /admin/users` (q, filter no_2fa|near_quota; returns
role, state, `sign_in` passkey|totp|off, `last_active`, quota, groups: lines 160-172), `POST /admin/users`
(invite with groups), `POST /admin/users/import` (CSV), `PATCH /admin/users/:id` (name, role, state, quota:
struct `Change` lines 527-535), reset, renew/withdraw invitation, `DELETE`, `GET /admin/users/:id/devices`,
`GET /admin/groups` (name + count, line 1076). Directory: `/admin/directory`, `/admin/directory/sync`.
UI has: table Person/Role/Storage/Sign-in/Last active (`ortus-admin-users.ts:706-716`), search, chips
"no 2-step"/"near quota" (681-684), photo toggle, row-click detail panel (role, quota, devices, invitation,
reset, suspend/reactivate, remove with typed confirm: 553-640), invite/sent/QR/directory dialogs, CSV import.
**Verdict: RESTYLES + ADDS** (table restyle; bulk selection, groups panel, seat column are new).

**Gaps.**
- (a) Layout: checkbox column + sticky bulk bar; Storage column dropped from the board (decide whether it moves to
  the detail panel; near-quota chip still needs it); 2-step shown as text label not badge; right-hand Groups panel
  takes the place of the current detail panel (detail panel must move to a drawer/dialog or a row page).
- (b) UI: multi-select + bulk Add to group / Change role / Require 2-step / Suspend; groups panel with counts
  and "New group"; seat counter in header; Guest role display.
- (c) Server: no bulk endpoint (bulk can loop `PATCH /admin/users/:id` client-side for role/state, with partial-failure
  handling for "last owner" and `seats_full`). No group CRUD: groups are only created implicitly by invite/import/
  directory (`admin_users.rs:416-460`); missing `POST /admin/groups`, rename/delete, add/remove members
  (`Change` has no `groups`). No per-person "require 2-step" (sign-in policy `PUT /admin/sign-in` is
  {password, session_idle_days, session_max_days} only, `core/src/auth/policy.rs:251-252`). No guest role: `Role` is
  Member/Admin/Owner (`core/src/auth/accounts.rs:106-111`); the nearest existing concept is partner organisations
  (`/admin/policy/partners`, `core/src/policy.rs:640-641`) whose people join shared rooms over Matrix
  (`chatShare`, `ortus-chat/src/api.rs:1221`; they appear as `local: false`, api.rs:92). They are not accounts, so they
  are not in `/admin/users`; "Guest · 1 room" and "Seat: Free" have no data. Seat counts are not in `GET /admin/users` (only total/groups/without_second_factor/
  near_quota, lines 211-218); they exist in `GET /workspace/billing` (hosted only) and `plans::seats_used`
  (`core/src/plans.rs:33`, counts active+invited). "Last active" exists (relative-time formatting is client side).
  Sign-in kind distinguishes passkey vs authenticator already.
- (d) Owner decisions: guests as a new account kind (room-scoped, seat-free) vs listing partner people vs dropping
  the row; what "Require 2-step"
  means (per-person flag enforced at sign-in, or a policy for a group); whether Storage/quota stays visible;
  seat counter in self-hosted (unlimited) mode: hide or show "N people".

**Tests to move.** `web/e2e/admin-users.spec.ts` (5 tests: invite/import/suspend via detail panel, rail entry,
per-locale page, board screenshot, directory connect). `a11y.spec.ts` axe on core screens. `hosted-signup.spec.ts`
touches admin console. Selectors on detail-panel buttons will break if the panel becomes a drawer.

**Size: L** (group CRUD + membership, require-2-step, guests model, bulk UX).

---

### AdminBilling ("Admin: plan and billing")

**Board.** Same admin nav. Plan card: "Team, yearly · € 60 a seat a year, plus VAT · renews 2 December 2027" with a
cancel-state note, "Manage billing". Seats card: "15 of 15 used" meter, −/number/+ stepper, "Save seats", live
price preview ("2 more seats: € 120 a year, invoiced now for the rest of the year"). Storage card: "38 GB of 300 GB"
meter, −/+ "extra blocks of 50 GB", "Save storage", note (20 GB a seat included; € 5 a month a block). Invoices
table: date, for, amount, status (Paid), PDF download. Footnote: downgrades never delete.

**Today.** `web/ortus-admin-billing.ts` (346 lines), route `/admin/billing` (shown only when hosted,
`web/ortus-admin.ts:197`). Server `core/src/hosted_billing.rs`: `GET /api/v1/workspace/billing` (plan, seats,
seats_used, seats_bought, storage_bytes, stored_bytes, status, interval, period_end, cancel_at, storage_blocks,
can_buy, unlimited: lines 253-273), `POST .../checkout`, `.../seats`, `.../storage`, `.../portal` (Stripe
customer portal), Stripe webhook. UI: dl of plan/seats/storage/renews-or-ends (192-211), past-due banner, number
inputs for seats + blocks with Save, checkout form with yearly/monthly radio (Free plan), "Manage billing" portal
button, "keeps" note. **Verdict: RESTYLES + ADDS** (cards/meters/steppers restyle; invoices + price preview new).

**Gaps.**
- (a) Three cards with progress meters and −/+ steppers instead of bare number inputs; plan headline sentence.
- (b) Price per seat, VAT note, proration preview text, storage price note, invoices table with PDF links,
  cancelled-state copy ("Ends … stays Team until then": `billing.ends` exists, the sentence does not).
- (c) No invoice list endpoint: invoices are reachable only via the Stripe portal (`hosted_billing.rs:9-11, 474`);
  need `GET /workspace/billing/invoices` (Stripe `/v1/invoices?customer=` → date, description, amount, status,
  `invoice_pdf`). No price data: `/workspace/billing` returns no amounts/currency; prices are Stripe lookup keys
  (`price()` line 192). Need price (unit_amount, currency, interval, tax behaviour) and a proration preview
  (Stripe `invoices/upcoming` or computed) for "2 more seats: € 120". "20 GB a seat included" vs current limits
  (`limits.storage_bytes`): confirm the plan formula matches.
- (d) Decisions: show prices from Stripe (live) vs fixed copy; VAT display per country; whether to preview proration
  exactly; PDF link straight to Stripe-hosted URL (third-party domain, sovereignty implication) vs proxied download.

**Tests to move.** `web/e2e/hosted-signup.spec.ts:151-156` (billing page heading + `billing.off` on a no-Stripe
install). No Stripe-path e2e exists; server tests in `hosted_billing.rs`.

**Size: L** (invoices + prices/preview endpoints, then UI). Restyle alone is S/M.

---

### Settings ("Your settings: sign-in and devices")

**Board.** One page with a left sub-nav (Profile, Sign-in, Devices, Notifications). Profile: avatar ("Change
photo"), Name, Language segmented (Polski/English/Українська), Time zone "Europe/Warsaw (14:52)". Sign-in: "You
sign in with passkeys … Keep at least two", passkey rows (device name, "Added 3 Nov · used today", Remove), "Add a
passkey", "Recovery codes · 8 left". Devices signed in: browser/app + OS, "This device", city · last seen, Sign out
per row. Notifications: toggle "Quiet during focus time and free hours" (calls still ring, rest as one summary),
"Email digest" segmented (Once a day 08:00 / Never / Every hour).

**Today.** Two pages: `web/ortus-settings.ts` (`/settings`, 647 lines: devices list `GET /me/sessions` +
`DELETE /me/sessions/:id` 252/430/467, language/text size/motion selects 486-520, app passwords 529-575, profile
name + photo 577-630, sign out here, leave/delete account and delete workspace 306-350) and `web/ortus-security.ts`
(`/settings/security`, 269 lines: passkeys list/add/remove 195-212, password 217-226, authenticator app 230-244,
recovery kit 248-255). Routes in `web/ortus-shell.ts:576-579`. Server: `/me/preferences` (language, text_size,
motion: `core/src/auth/personal.rs:330-331`), `/me/profile`, `/me/sessions` (agent, address = IP, methods,
created_at, last_seen_at, current: personal.rs:167-168), `/me/security` (passkeys with created_at + last_used_at:
`core/src/auth/routes.rs:303`; recovery codes left), `/me/passkeys*`, `/me/photo`, `/me/app-passwords*`.
Notification quiet hours/DND: `PATCH /notifications/settings` (quietFrom/quietTo/dnd, `core/src/notify.rs:237-239,
375-377`), UI only in the notification centre (`web/ortus-notifications.ts:238, 305`).
**Verdict: REPLACES the layout (merges /settings + /settings/security into one sub-navigated page), RESTYLES the parts,
ADDS time zone, digest, focus-aware quiet.**

**Gaps.**
- (a) Sub-nav + sections; language as segmented control (3 shown; 8 languages exist: needs a select fallback);
  device rows with icon, "This device" tag; passkey rows with added/used.
- (b) Time zone field; notifications section in settings; email digest; "Recovery codes · N left" inline (exists on
  security page). Board has no place for: password, authenticator app, app passwords, text size, motion, leave
  account, delete workspace, phone sign-in link (`/me/phone-link`): must keep them (goal: no feature lost).
- (c) No time zone preference in core (`/me/preferences` = language/text_size/motion only); no email digest
  setting or digest job (notify.rs has quiet hours + dnd only); no "focus time/free hours" link to calendar (quiet is
  fixed from/to); sessions carry IP, not a city: geo-IP lookup needed or show IP/"approximate"; session agent is a raw
  UA string (prettifying "Firefox on macOS"/"Ortus for iPhone" is client parsing or a server field).
- (d) Decisions: geo-IP source (sovereign/offline DB, e.g. bundled db-ip lite) or no city; whether digest is a new
  core job; where password/TOTP/app passwords/danger zone live in the new nav (likely extra sub-nav items).

**Tests to move.** `web/e2e/sign-in.spec.ts` (security page: password + authenticator, passkey add, per-locale
security page), `account.spec.ts` (menu → settings, photo add/remove, phone sign-in code), `app-passwords.spec.ts`,
`first-day.spec.ts:130-166` (text size/motion/language/name; settings screenshot vs board),
`notifications.spec.ts` (quiet/dnd), `a11y.spec.ts`. URLs `/settings/security` and anchors (#devices, #apps…) are
used by sign-up redirect (`web/ortus-sign-up.ts:74` → `/settings/security?welcome`); no phone code links to
`/settings*` (grep of ortus-ios/Ortus and ortus-android app+kit), so merging the pages breaks no phone deep link.

**Size: L as drawn** (time zone, email digest and device city are new server data; M if those are deferred).

---

### SignUp ("Sign up at app.ortus.cc", hosted)

**Board.** Top bar: Ortus logo, "Already have a workspace? Sign in". Left form: "Create an Ortus workspace", lead;
Your name; Your own email (code goes there); Workspace name with `.ortus.cc` suffix and live "This name is free";
Your mailbox `@lumen.ortus.cc`; terms + privacy checkbox; "Send me a code". Right: plans panel (Free: 5 people,
5 GB, calls of 4 for 40 min, 50 mails/day; Team: € 5 per seat a month billed yearly, € 6 monthly, 20 GB a seat,
calls up to 50). Below: "Next step" code card (6-digit code, spam hint, "send a new code", "Create lumen.ortus.cc").

**Today.** `web/ortus-hosted-signup.ts` (358 lines) on the hosted front; server `core/src/hosted_front.rs:248-259`:
`GET /api/v1/hosted` (signup_open, domain, pow_bits: 275-282), `GET /api/v1/hosted/names/:name` (valid/available),
`POST .../challenge` (proof of work, `web/pow.ts`), `POST .../signup`, `POST .../signup/verify` → web ticket URL,
lands owner on `/` (hosted_front.rs:696-701). All fields exist (name, email, workspace with live check, mailbox,
terms, code, spam hint; strings `en.ts:566-585`). Self-hosted open sign-up is separate: `web/ortus-sign-up.ts`
(`/sign-up`, `core/src/auth/signup.rs:457-459`). **Verdict: RESTYLES + ADDS** (plans panel, two-column layout,
code card shown under the form instead of replacing it).

**Gaps.**
- (a) Two columns with plans panel; inline suffix/prefix adornments (`.ortus.cc`, `@name.ortus.cc`); code step as
  a second card on the same page.
- (b) Plans panel; "privacy notice" link (only terms today: hosted-signup.ts:332-335); "send a new code" link
  (no resend endpoint or UI; `hosted_front.rs:16-19` only says the same code may be reused with another name when
  the name was taken meanwhile; whether re-POSTing `/signup` re-sends within the rate limits is unverified);
  "Already have a workspace? Sign in" needs a target (no central sign-in on app.ortus.cc).
- (c) Plan limits/prices are not served by `GET /api/v1/hosted` (only signup_open/domain/pow_bits); the panel would
  be hard-coded copy unless `about` returns plan limits (`core/src/plans.rs`) and Stripe prices. No "find my
  workspace by email" endpoint (also needed by SignIn board).
- (d) Decisions: plan numbers source of truth (copy vs config). Board figures match `core/src/plans.rs:144-166`
  (Free: 5 seats, 5 GB, calls 4 people/40 min, 50 mails/day; Team: 20 GB a seat + add-on, calls 50), except Free sends
  only 10 mails/day in its first 7 days (plans.rs:160-164) and Team's 500 mails/seat/day is not shown; where "Sign in" goes from app.ortus.cc; privacy notice page exists?

**Tests to move.** `web/e2e/hosted-signup.spec.ts` (axe on sign-up page, full sign-up to owner landing, operators'
console), `sign-up.spec.ts` (self-hosted open sign-up, 2 tests), `a11y.spec.ts`.

**Size: M as drawn** (plans panel as static copy; L if prices are served and find-workspace is added).

---

### SignIn ("Sign in with a passkey")

**Board.** Centered card: "Sign in to Lumen Studio" + `lumen.ortus.cc`. Option 1 "On this computer": passkey,
"Sign in with a passkey". Option 2 "Use a phone": QR to scan with the Ortus app or phone camera, confirm there.
Links: "Email me a sign-in link", "Not your workspace? Find it by email". No password form shown.

**Today.** `web/ortus-sign-in.ts` (219 lines): passkey button (`passkeys.ts`, `POST /session/passkey/options` +
`/session/passkey`: `core/src/auth/passkeys.rs:536-537`), optional password form + TOTP code step + recovery code
(routes.rs:532-534), external providers / SAML buttons (`GET /session/providers`, external.rs:735), link to
`/sign-up` when open. Password visibility follows the policy (`signIn.withPassword` link, line 206).
**Verdict: RESTYLES + ADDS.**

**Gaps.**
- (a) Workspace-branded heading (needs workspace display name + address before sign-in); two option tiles.
- (b) "Use a phone" QR sign-in; "Email me a sign-in link"; "Find it by email". Must keep password, recovery code
  and external/SAML providers (not on board).
- (c) Cross-device QR: browser WebAuthn hybrid (caBLE) works with the existing passkey endpoints and no server change
  if the QR is the browser's own; an Ortus-app-scan QR needs a new web-initiated pending session (create → QR →
  app approves → web polls/SSE). Existing tickets go the other way: `/me/phone-link` (web → phone,
  `core/src/auth/phone_link.rs:254-256`) and `/me/web-ticket` (phone → web via link, `web_ticket.rs:225-227`).
  No magic-link endpoint (no "sign-in link" in `core/src/auth`). No workspace display name in `GET /site`
  (signup.rs:345-355: website, signup_open, hosted…). No find-by-email (hosted directory lookup + mail out,
  must not leak existence).
- (d) Decisions: allow email links at all (weaker than passkeys; policy toggle?); app-scan QR vs native hybrid;
  find-workspace privacy behaviour (always "we sent it if it exists").

**Tests to move.** `web/e2e/sign-in.spec.ts` (8: password+TOTP, recovery, passkey sign-in, per-locale errors,
"no password form" policy), `admin-signin.spec.ts` (policy), `web-ticket.spec.ts`, `account.spec.ts:67` (phone code),
`a11y.spec.ts:29` (sign-in axe), `pages.spec.ts` (redirect to sign-in in each locale).

**Size: L** (QR session + magic link + find-by-email are server work; restyle alone S).

---

### FirstRun ("First run: set up the workspace")

**Board.** Desktop shell with rail (Today, Mail, Chat, Calendar, Apps). Heading "Welcome to Lumen Studio, Maja",
"Your workspace is ready at lumen.ortus.cc". Checklist "Set up your workspace · 2 of 5 done" (meter): Add a
passkey (done, device + time), Invite your team (done, names), Connect your domain (use lumen-studio.pl for mail;
Connect), Move your mail from another service (Start a move), Install the phone apps (QR: install, then scan again
to sign in). Right: empty Today "Nothing needs you yet …".

**Today.** Three related pieces, none matching: `web/ortus-admin-overview.ts` (`/admin`, `GET /admin/overview`:
six go-live steps recovery_kit, domain, people, sign_in, data, restore: `core/src/first_run.rs:92-104, 195-196`,
self-hosted oriented); `web/ortus-welcome.ts` (`/welcome`, newcomer first day: secure, policies, team via
`/me/welcome`, personal.rs:335-336); `web/ortus-setup.ts` (`/setup`, create first owner from setup token).
Hosted sign-up lands on `/` = `web/ortus-today.ts`. Data available: passkeys (`/me/security`), people/invitations
(`/admin/users`), mail domains (`ortus-mail/src/admin.rs:187-189` `/mail/admin/domains`), mailbox import
(`ortus-mail/src/import.rs:1022-1046`, Admin › Migrations), phone link QR (`/me/phone-link`, web
`ortus-phone-link.ts`). **Verdict: ADDS** (a new owner checklist on Today; overlaps the admin overview).

**Gaps.**
- (a) Checklist card on Today with progress meter and inline step actions; done-rows show detail (device/time, names).
- (b) Step set differs from `/admin/overview` (no passkey/domain-for-mail/mail-move/phone steps there; it has
  recovery kit, sign-in policy, data place, restore test). Store-install QR (App Store / Play) + then sign-in QR.
- (c) No endpoint aggregates these five; "Connect your domain" = mail domain verified (ortus-mail), not
  `public_address` used by first_run.rs:94; "Move your mail" status from imports; "Install phone apps" needs a
  "has a phone" signal (push devices `/me/push-devices` or phone-link used). Either extend `/admin/overview` with a
  hosted step list or compose client-side from apps' endpoints (core must not know mail internals: app sections pattern).
- (d) Decisions: one checklist for hosted owners vs self-hosted (keep `/admin` overview for ops facts?); dismissal
  ("hide when done"); store links availability (iOS in review, Play internal) before showing install QR.

**Tests to move.** `web/e2e/admin-overview.spec.ts` (6: six steps, data confirm, second owner, locale, screenshot,
app section), `first-day.spec.ts` (welcome flow, 9), `hosted-signup.spec.ts:53` (lands in workspace as owner),
`pages.spec.ts:29-39` (setup page).

**Size: L** (new aggregate step model across core + mail; UI M).

---
Phone paths: `ios/` = `~/git/ortus-ios/`, `and/` = `~/git/ortus-android/`, `app/` = `and/app/src/main/kotlin/cc/ortus/app/`.
Both apps mirror each other (same screens, same kit calls); neither has any of the boards' new features yet.
All five boards share a floating glass tab bar Mail · Chat · Calls · Calendar · More (Phone.dc.html, PhoneCalendar.dc.html).

### Phone (inbox)

**Board.** Header "Inbox" with Search, Filter and Apps buttons; segmented pills "Needs you · 4" / "Everything".
One mixed list: approval (requester, "due 14:00", title, amount/preview), mail (sender, time, subject, preview),
chat room message (#room, author, text), document comments ("2 comments for you", quote). Upcoming-call banner
"In 1 h 8 min · Client review · Join" above the floating tab bar.

**Today.** iOS `ios/Ortus/Views/InboxView.swift:6-126` (category chips Important/Other/Feeds :20-38, folder menu
:71-86, compose :65-69; rows without preview :135-163 though `Email.preview` exists, `ios/OrtusKit/Sources/OrtusKit/Mail.swift:39`).
Android `app/Screens.kt:198-238` (folder chips Inbox/Sent/Archive/Trash, no categories, no preview). Approvals only
under More → For You (`ios/.../ForYouView.swift`, `app/Screens.kt:447`). **Verdict: RESTYLES Mail tab + ADDS a
unified "Needs you" feed** (the Inbox becomes cross-app; decide whether the Mail tab keeps the pure mail list).

**Gaps.**
- (a) Pills, two-line rows with preview, kind badges, floating bar, join banner.
- (b) Mixed feed, Needs-you/Everything toggle, Filter, Apps grid entry, Join banner. Android lacks mail categories.
- (c) No aggregate "needs you" endpoint. Pieces: approvals `/docs/reviews/mine` (`Work.swift:35`; kit `Review` has no due
  time or requester, `Work.swift:11-22`, `Models.kt:93`, though ortus-docs returns `by` per review,
  `ortus-docs/src/review.rs:215`), room unread counts (no last-message preview), doc comments
  only per document (`Docs.swift:25`; no "comments for you" query), notices `notices()` (`Notices.swift:89`, the
  nearest cross-app feed), upcoming call from `events()` but `Event` has no call/room link.
- (d) Is "Inbox" the Mail tab (board highlights Mail) or a separate home? What counts as "needs you" (server rule vs
  client)? Where does Drive go once the Drive tab is dropped (More / Apps)?

**Tests.** iOS `OrtusUITests/WelcomeTests.swift` `testThePhoneBecomesTheKey` (:30; tab buttons More/Drive/Mail
:38-39,:78-84, search/bell :44-74, folders/Sent/Inbox :106-120, compose, More → decide :142-147);
`StoreScreenshots.swift` (:23, shots 1-mail…). Android `androidTest/.../NavigationTest.kt` (bell badge :20/:29,
search hit :37, `theSectionIsNamedDrive` :57 conflicts with the new tab set), `WelcomeTest.kt` `thePhoneBecomesTheKey` (:75),
`StoreScreenshots.kt` (:38).

**Size: L** (aggregate feed endpoint across apps + new UI on both phones).

---

### PhoneChat (chat room)

**Board.** Header: back to chats, "#harbour-library", "5 people · Jonas is a guest", E2E lock, Start a call.
"Today" divider; message rows avatar + "Name · time", "(guest)" label, image attachment with file name · size; own
message as a right bubble with "12:05 · Read by 3". Composer "Message #harbour-library" with Attach and Send.

**Today.** iOS `ios/Ortus/Views/ChatViews.swift:104-309` (sealed caption :147-158, rows :225-257, composer :173-186,
call button :194-200, hidden in sealed rooms). Android `app/Screens.kt:677-799` (header + Call :731-746, rows :747-768,
composer :771-797; call hidden when sealed :745). **Verdict: RESTYLES + ADDS.**

**Gaps.**
- (a) Header subtitle, lock icon in header, day dividers, own-message bubbles (today all left-aligned rows).
- (b) Attachments (send + preview), read receipts, guest labels, call from an E2E room.
- (c) Kits: `ChatMessage` = id, sender, text, at, thread, deleted, sealed, replies (`Chat.swift:65-77`, `Models.kt:27`);
  only `say(text)` (`Chat.swift:110`). Server (ortus-chat) already has more: room GET returns `members`
  (`api.rs:309`, so "5 people" is kit+UI), messages can carry a Drive `file` id sent as a link (`api.rs:692-693,
  855-868`; upload itself via Drive `/drive/uploads`), partner people are `local: false` (api.rs:92: "guest" label
  could map to that). Missing server-side: read-by per message (only own marker `POST /chat/rooms/:room/read`,
  api.rs:1229), image preview/size on the message, attachments in sealed rooms.
- (d) Read receipts in E2E rooms (privacy, opt-out?); calls in sealed rooms (today deliberately hidden); guests model.

**Tests.** iOS `WelcomeTests.swift` `testAnEndToEndRoomOpensAndSends` (:287; ids `message`, `sendChat`, `opened`),
`testSignInOnThePhoneFromTheWeb` (:185, Chat tab → `call`). Android `EndToEndTest.kt` `anEndToEndRoomOpensAndSends`
(:73), `WelcomeTest.kt` `aPhoneSignInCodeFromTheWeb` (:153, `call`/`hangUp` :190-201).

**Size: L** (read receipts are new server data; members/file links are kit + UI).

---

### PhoneCall (call)

**Board.** Title "Client review, Harbour Library", "24:18 · 6 people", "End-to-end" badge. Large active-speaker tile
(name + org), self-view tile "You, camera on", strip "JB Jonas, SR Sofia, +2 more". Controls: Mute, Turn camera off,
Share screen, Speaker, Leave (red).

**Today.** iOS `ios/Ortus/Views/CallView.swift` (room title :30, status :65-67, remote grid :68-86, 96x128 self PiP
:82-84, Mute/Camera/Speaker/Flip/Hang up :87-99; engine `ios/Ortus/App/NativeCall.swift`, receive-only screen share :128).
Android `app/CallScreen.kt:41-121`, engine `app/NativeCall.kt:170` (same). **Verdict: RESTYLES + ADDS.**

**Gaps.**
- (a) Speaker layout + participant strip instead of grid; title with timer; E2E badge.
- (b) Elapsed time, people count, active speaker, "+N more", Share screen from the phone (not implemented: ReplayKit
  broadcast extension on iOS, MediaProjection on Android), Flip camera is on today but not on the board (keep).
- (c) Kits: `CallInfo` sessions have muted/camera/screen + names (`Calls.swift:18-36`, `Calls.kt:23`). Server
  (ortus-calls) already returns `startedAt`, room name and kind (`ortus-calls/src/api.rs:70, 122`): timer is kit+UI.
  Missing: person org/title (directory), active-speaker (derive client-side from audio levels), E2E flag.
- (d) Phone screen share in scope for V1? Where Flip goes.

**Tests.** Same call steps as above (`call`, `hangUp`, `mute`, `camera`, `speaker` identifiers). Kit tests
`and/kit/src/test/.../CallsTest.kt`.

**Size: M** (L if phone screen sharing is included).

---

### PhoneCalendar (calendar day)

**Board.** "Wednesday", "2 December · 3 meetings · 2 h focus left"; This week and New event buttons; week strip
M–S with dates; vertical timeline 09:00–18:00 with now line 13:52; events with kind (Focus/Approval/Call), duration,
done state, people count, room link (#wola-courtyards), Join on the next call; floating tab bar.

**Today.** iOS `ios/Ortus/Views/CalendarView.swift` (week strip already :23-41, weekday title :21-22, `EventCard` list
with RSVP :70-107; kit `ios/OrtusKit/Sources/OrtusKit/Calendar.swift:31,38`). Android `app/Screens.kt:323-354` (date
title with ‹/› buttons, no week strip, plain cards). **Verdict: RESTYLES (iOS) / mostly REBUILDS (Android).**

**Gaps.**
- (a) Timeline grid with now line; kind colours; done/dimmed past events; summary line.
- (b) Join button, room link, New event, This week (week view).
- (c) Kits: iOS `Event` has attendees/organizer/location/calendar (`Calendar.swift:10-27`); Android `Event` lacks
  attendees (`Models.kt:80`); neither has kind/focus/done/room link or a create call. Server (ortus-calendar) already has
  `POST /calendar/events` (addEvent) and a `focus` flag from `X-ORTUS-KIND` (`ortus-calendar/src/api.rs:223`), and
  `/calendar/free`. Missing server-side: "Approval"/"Call" kinds, an event→chat room/call link, "done" state.
- (d) Is "Focus" a real event type (calendar) and "Approval" an event? Week view in scope?

**Tests.** iOS `StoreScreenshots.swift` (5-calendar), Android `StoreScreenshots.kt` (Calendar by text :60-87).
No functional calendar UI test on either phone.

**Size: L** (room/call link + kinds on server; create + focus are kit + UI).

---

### PhoneSearch (search)

**Board.** Field "Search Lumen Studio" + Cancel; kind chips All/People/Files/Mail/Rooms; grouped results: Rooms
(people, unread), Files (type badge, owner · time), People (title), Mail (subject, sender · time) with highlighted
matches; "Recent searches" chips.

**Today.** iOS `SearchView` in `ios/Ortus/Views/NoticeViews.swift:71-127` (`.searchable`, 300 ms debounce, flat list
with app label), opened as sheet from TopBar (`TopBar.swift:49`) or More (`MainTabs.swift:78`). Android
`app/Screens.kt:518-543` (submit on IME only, `SearchHits` `Navigation.kt:57-64`). Kit `search(words)` → `GET /search?q=`
(`Notices.swift:108-113`; server `core/src/search.rs:503`). **Verdict: RESTYLES + ADDS.**

**Gaps.**
- (a) Full-screen search with Cancel, chips, section headers, highlight.
- (b) Kind filter, grouping, highlights, recent searches (local storage), people results in-app (today open on web,
  `and/.../Search.kt:15-16`).
- (c) No kind filter param on core `/search` (`core/src/search.rs:503`, server not read further); `SearchHit` = app, id, title, snippet, at, meta{path,start,from} (+kind,mime on
  Android, `Models.kt:115-116`): no highlight ranges, no owner, no room unread/people count, no person title.
  Grouping can be client-side by `app`.
- (d) Recent searches stored on device only (privacy) vs synced.

**Tests.** Android `NavigationTest.kt` `aSearchResultOpensItsItem` (:37); iOS `WelcomeTests.swift` search button
(:44-74). Kit `and/kit/src/test/.../SearchTest.kt`.

**Size: M** (L if server adds kind filter + highlight ranges; web Search board likely needs the same).

---

### Phone apps today

**Navigation.**
- iOS: root `ios/Ortus/App/OrtusApp.swift:9-34` switches Join / Welcome / `MainTabs`. System `TabView`
  (`ios/Ortus/Views/MainTabs.swift:24-30`): Mail (`InboxView`), Chat (`ChatsView`), Calendar, Drive, More (tags 0-4,
  `AppModel.tab`, `AppModel.swift:17`; push sets the tab, `Notifications.swift:31`). More is a `List`
  (`MainTabs.swift:57-91`): identity, For You (approvals/tasks, if apps on), Notifications, Search, Admin (role), Sign out.
  Search + bell on every tab via `.topBar()` (`ios/Ortus/Views/TopBar.swift:10-62`, sheets :45-60). No Calls tab, no Apps grid.
- Android: root `app/MainActivity.kt:103-117` → `Tabs(model)` (`app/Screens.kt:131-195`), `Scaffold` + M3
  `NavigationBar` `Sections` (`app/Navigation.kt:25-35`): Mail, Chat, Calendar, Drive, More; hand-rolled `Place` back
  stack (`Screens.kt:134, 171-192`); `TopActions` search + bell (`Navigation.kt:42-53`); `MoreScreen` `Screens.kt:431-445`.
- For the floating tab bar: replace Drive with Calls (needs a calls list/history screen: none exists; calls are
  started from rooms only; `app.calls` string exists in iOS `en.lproj/Localizable.strings:24`); move Drive under More/Apps;
  custom overlay bar (iOS: hide system tab bar or custom container; Android: custom composable over content with
  insets) with content padding so lists scroll under the glass.

**Theme / colour.**
- Both force dark: iOS `.preferredColorScheme(.dark)` (`OrtusApp.swift:12`); Android unconditional
  `darkColorScheme(...)` (`MainActivity.kt:104`, manifest `Theme.Material.NoActionBar`). No light theme (the goal asks
  to keep one).
- Tokens are close but not exact: background #0B0D12 (vs #0a0b10), accent #8C9EFF (vs #8ea2ff), teal matches
  #4FD1C5. iOS `ios/Ortus/App/Theme.swift:4-13` (Swift enum, no colour assets); Android top-level vals
  `MainActivity.kt:28-34` (no Theme.kt, no colors.xml).
- Orange/lime/red are not tokens: iOS uses system `.orange`/`.red` and inline RGB (`TopBar.swift:33`,
  `CallView.swift:95`); Android has scattered literals 0xFFF5A35B, 0xFFFFA94D, 0xFFFF7A6E, 0xFFFF6B6B, 0xFFFF8A80,
  0xFFE5484D (`Screens.kt:230,262,312,376,442,470,742`, `CallScreen.kt:88,115`, `ListStatus.kt:29`). Lime absent.
- Geist is not bundled on either (no font files, no `UIAppFonts`, no `res/font`); system fonts / default M3 Typography.
- Plan: one token file per app (iOS `Theme` + asset catalog with light/dark variants; Android `Theme.kt` with
  light/dark `ColorScheme` + Geist `FontFamily`), then replace the literals above.

**Localisation.**
- Source of truth: iOS `ios/Ortus/Resources/{en,pl,uk,de,fr,ar,es,it}.lproj/Localizable.strings` (~223 keys each) +
  `Localizable.stringsdict` (21 plural keys) + `InfoPlist.strings`; no `.xcstrings` catalog. `project.yml:62`
  `CFBundleLocalizations`. Keys are dotted with format suffix (`"chat.replies %lld"`), used as `LocalizedStringKey` /
  `String(localized:)`, some built dynamically (`"inbox."+category`, `InboxView.swift:98`; `"app."+app`, `NoticeViews.swift:110`).
- Android: `and/tools/strings.py <ios Resources dir>` (run from the Android repo) rewrites
  `app/src/main/res/values[-xx]/strings.xml`: dots → underscores, `%@`/`%lld` → `%1$s`/`%1$d`, XML escaping.
  It ignores `.stringsdict`.
- Drift: Android `values/strings.xml` has hand-written `<plurals>` (`notify_unread` :71-74, `chat_replies` :221-224)
  and `tab_mail/tab_chat/tab_calendar/tab_drive` (:25-28) that iOS does not have under those keys (iOS uses `app.*`);
  re-running strings.py would drop them. `and/ci/check.sh:8-11` only checks equal key sets across languages.
- A new screen must: add keys to all 8 iOS `.strings` (+ `.stringsdict` for plurals), run strings.py, re-add Android
  plurals/tab keys by hand (or first teach strings.py `.stringsdict` → `<plurals>`, recommended before tranche 12),
  keep key sets equal; Arabic RTL is covered by `WelcomeTests.swift:553-570`. Same 8 languages as the web.

**Test identifiers to keep stable** when restyling: `search`/`openSearch`, `bell`/`openNotifications`, `compose`,
`folders`, `call`, `hangUp`, `mute`, `camera`, `speaker`, `message`, `sendChat`, `opened`, `locked`, `unverified`,
`recoveryOpen`, `decide`, `me`, `signOut`. Tab-label taps (`tabBars.buttons["Drive"]`, Android Drive section test)
must change with the new tab set; store-screenshot tests on both phones will need new frames.
