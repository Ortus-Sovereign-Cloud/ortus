# Ortus Next UI audit: Today, command bar, search, notifications, mail, chat, calls

Boards: `~/git/ORTUS-NEXT-UI-design.local/published/project/*.dc.html` (sample names/numbers are fake).
Repos read at their current checkout (2026-12-04). No code was changed.
Sizes: S = restyle (<1 day), M = new UI on existing data, L = new server data + UI.

Notes that apply to all boards:
- The palette matches `ortus-core/web/src/styles.css`. New values: line `#15171e` (today `--ortus-line` is `#1e2129`), active rail item `#1a1d29` (today `--ortus-hover` is `#1e2230`), muted icon `#6b7182`, link hover `#b8c4ff`, and "glass" fills `rgba(28,31,44,.62–.72)` / `rgba(24,27,39,.78)` with `inset 0 1px 0 rgba(255,255,255,.05–.07)` plus a drop shadow. **The boards use no `backdrop-filter`.** Modal boards (Command, Notifications, MailCompose, ChatNewRoom, ChatVerify) sit over a dimmed copy of the page (`opacity .35; filter: blur(2px)`).
- Where a board leaves out something the current screen has, this audit says **"not shown, confirm keep or drop"**. That does not mean the feature should be removed.

---

### Main (Today)

**Board.** Rail (72 px, icons only: logo, Today, Mail, Chat, Calls, Calendar, Drive, People). A glass **top bar** shows the organisation name ("Lumen Studio · Today, Wednesday 2 December"), a wide "Search, or run a command ⌘K" button, a bell ("Notifications, 3 new") and the avatar. Below it:
- a greeting "Good afternoon, Maja" and a summary line "4 things need you before the 15:00 client review";
- a 3-column grid. **Needs you** (2 columns) is one cross-app list with a coloured dot per kind (approval due 14:00 "in 1 h"; a mail with 2 attachments; a chat mention; a document with "2 comments for you"). **Next** has the next event as a card with a "Join call" button and 6 people, then 2 more events;
- **Picked up where you left off**: 4 tiles (a sheet edited 20 min ago, a document, a folder with 48 files, a chat room with 6 unread).

**Today's screen.** `ortus-core/web/src/components/ortus-today.ts` (greeting + date + a grid of per-app cards). Each card is a custom element that an app ships as `/assets/apps/<id>/today.js`; they are loaded at `ortus-today.ts:77-82`. The cards and what they call:
- `ortus-mail-today`: JMAP;
- `ortus-chat-today`: `GET /chat/rooms`;
- `ortus-calendar-today`: `GET /calendar/events?from&to`;
- `ortus-calls-today`: `GET /calls/live`;
- `ortus-drive-today`: `GET /drive/special?which=recent`;
- `ortus-tasks-today`: `GET /tasks/mine`;
- `ortus-approvals-today`: `GET /docs/reviews/mine`.

The shell mounts Today at `ortus-shell.ts:588-590`. **The board REPLACES this screen.** The per-card layout becomes three cross-app sections.

**Gaps**
- (a) Layout and visuals
  - There is no top bar today. The bell and avatar live at the bottom of the rail (`ortus-shell.ts:497-543`). See Shared.
  - Today is a free grid of cards (`ortus-today.ts:33-38`). The board has fixed sections: a 2:1 grid, then a 4-column grid.
  - The date moves into the top bar.
  - The "All apps" link (`ortus-today.ts:119`) is not shown. Confirm keep or drop.
- (b) Missing UI
  - One "Needs you" list that mixes approvals, mail, mentions and doc comments, with relative due times ("in 1 h").
  - A "Next" column with a **Join call** button on the event.
  - A "Picked up where you left off" row of mixed kinds.
  - The summary sentence.
- (c) Data that does not exist
  - **Architecture decision:** `ortus-today.ts:8-13` says "core knows nothing of what is in them". A unified feed breaks that per-app card contract. Choose one:
    - a new core aggregation contract, e.g. each app exposes "needs you" items to core, like `search::index`;
    - or the client fans out to existing endpoints: notifications with kind approval/mention (`GET /notifications`), `/mail/catch-up`, `/docs/reviews/mine`, `/tasks/mine`.
  - **Doc comments addressed to me:** there is no notifier. Only docs review approvals call `notify::add` (`ortus-docs/src/review.rs:406`).
  - **Recents across apps:** only Drive has one (`ortus-drive/src/store.rs:892`, `GET /drive/special?which=recent`). Nothing records "last opened" for docs, sheets or chat rooms. Chat unread is on `GET /chat/rooms`.
  - **Join call on an event:** calendar events have no call link. `ortus-calendar/src/api.rs` stores only `LOCATION` (line 216). Calls are bound to chat rooms (`/calls/rooms/:room`), not to events.
  - **Organisation name** for the top bar: neither `Me` (`ortus-core/web/src/api.ts:69`) nor `Site` (`api.ts:143`) carries one. It needs an instance/org name on `/me` or `/site`.
- (d) Owner decisions
  - Does Today stay extensible per app (cards), or does core own a fixed layout?
  - The summary line "4 things need you before the 15:00 review" reads as a generated summary. It can be a template; confirm it is not an AI feature.
  - Which kinds count as "Needs you"?
- **E2E tests to move:** `ortus-core/web/e2e/shell.spec.ts` ("the start page greets the person, with a card from each app that has one"); `ortus-mail/web/e2e/today.spec.ts`; `ortus-chat/web/e2e/today.spec.ts`; the calendar, drive and tasks `today.spec.ts` files in those repos; `ortus-core/web/e2e/a11y.spec.ts` (core screens under axe).
- **Size: L.** A new aggregation contract, recents, event→call link and org name, plus the new top bar.

---

### Command (⌘K command bar)

**Board.** A centred glass dialog (680 px) over the blurred page:
- a query field with an `esc` hint;
- **Actions**:
  - "Ask #harbour-library for the latest renders · Ortus suggests" (a suggested chat message);
  - "Start a call with #harbour-library · 5 people online";
  - "Schedule a Harbour Library site visit · first time all are free: Thursday 10:00";
- **Found**: mixed hits with kind badges (Sheet / Mail / Chat / Person, with job title) and `<mark>` highlights;
- a footer: ↑↓ move, ↵ open, ⌘↵ all results, "Searches mail, chat, files, people and calendar".

**Today's screen.** `ortus-core/web/src/components/ortus-search.ts`. It is a `<dialog>` that opens on Ctrl/⌘K (`:273-281`) and calls `GET /search?q=&app=&limit=40` (`:305`). The server side is `ortus-core/src/search.rs:456-509`. Commands are two regex-built rows, "Book with <from>" and "Write about <q>" (`:315-323`). It has filter chips (All/Mail/Files/Events + `from:` + `has:attachment`, `:394-398`). Results are grouped into mail, drive (as a 3-column file grid), calendar and people (`GROUPS`, `:27-32`).

**The board RESTYLES ortus-search.ts.** Today that file is search and commands together. The board splits it: the dialog becomes a quick command bar, and the full results move to the new Search screen.

**Gaps**
- (a) Layout and visuals
  - Glass dialog: today it is a solid `--ortus-surface` with a 0.55 black backdrop (`:48-61`). It is narrower (680 vs 760).
  - It has a mixed "Found" list with kind badges. Today groups are by app, with a file grid.
  - The filter chips are not shown. Confirm they move to the Search page.
  - Footer hints are `kbd` styled.
- (b) Missing UI
  - An "Actions" section ranked above the hits.
  - ⌘↵ "all results" opening the Search page.
  - Chat and Person hits. **Chat is indexed** (`ortus-chat/src/index.rs:35-40`), but the UI drops it: `GROUPS` has no chat entry (`ortus-search.ts:27`).
  - The person's job title.
  - "Start a call with <room>": it can deep-link `/calls?room=`.
  - "Schedule … first time all are free": `GET /calendar/free` exists (`ortus-calendar/src/api.rs` routes).
- (c) Data that does not exist
  - **Presence ("5 people online"):** there is no presence anywhere in the Rust servers. Grepping `presence|online` finds nothing relevant.
  - **Job title on people hits:** check that the people index meta carries it (it is not in `Hit.meta`, `ortus-search.ts:17`).
  - **Ranking across kinds:** the server returns one list; the client groups it.
- (d) Owner decisions
  - **"Ortus suggests"** (a drafted message to a room): is it an AI/LLM feature or a rule-based template? This decides where it runs and whether it is a paid add-on.
  - Should presence exist at all (privacy, sovereignty)?
- **E2E tests to move:** `ortus-core/web/e2e/search.spec.ts` (2 tests: "Ctrl K opens the search in …", "a search with nothing found offers its commands, and Escape closes it"); `a11y.spec.ts`.
- **Size: M** for the restyle, chat/person groups and calendar-free/call actions. **L** if presence or "Ortus suggests" go in.

---

### Search (search results page)

**Board.** Rail, then a glass top bar holding a search form (value "harbour", a clear button). The main area:
- "47 results for 'harbour'";
- kind tabs with **per-kind counts** (All 47, Mail 18, Chat 12, Files 11, People 2, Events 4);
- **When** select (any time, past week, past month) and **From** select (people);
- results in sections:
  - Files: 3 rows with type badge, owner and age;
  - Mail: 2 rows plus "Show all 18 mails";
  - Chat: 1 row plus "Show all 12 messages";
- a **Preview** aside (340 px) for the selected file: path "Drive › Harbour Library", the sheet's first rows as a table, "Edited by … · shared with #harbour-library", and **Open** / **Share** buttons.

**Today's screen.** None. Search exists only as the ⌘K dialog (`ortus-search.ts`). The shell has no `/search` route (`ortus-shell.ts:574-620`). **The board ADDS a new screen**, e.g. `/search?q=`, to be wired into `screen()`.

**Gaps**
- (a) Layout: a new page with a 2-pane layout (results 520 px+, preview 340 px+).
- (b) Missing UI
  - Kind tabs with counts.
  - When and From selects. Today `from:` is typed text only.
  - "Show all N" per section.
  - Preview pane, and Share from the results (reuse Drive's share dialog).
  - The selected row is `aria-current`.
- (c) Data that does not exist
  - **Totals and per-kind counts:** `/search` returns at most `limit` (≤100) hits with no total and no per-app counts (`search.rs:487-493`).
  - **Date filter:** `Query` has only words, from, attachment and app (`search.rs:277-282`). There is no `after:`/`before:`.
  - **Paging/offset** for "Show all".
  - **From facet list:** there is no distinct-senders query.
  - **Preview:** Drive has `GET /drive/items/:item/text` and `/thumbnail`. A sheet *table* preview needs docs/sheet cell data. "Shared with #room" needs Drive shares (`GET /drive/items/:item/shares` exists) plus room names.
- (d) Owner decision: should the page also search tasks and docs? Both are indexed: `ortus-tasks/src/index.rs` and `ortus-docs/src/lib.rs` reference the core index.
- **E2E tests:** none for a page. Extend `ortus-core/web/e2e/search.spec.ts` and `a11y.spec.ts`.
- **Size: L.** Counts, date filter and paging are server work in `search.rs`. The page and preview are M on their own.

---

### Notifications

**Board.** A dialog panel (440 px) over the dimmed page.
- Header: "Notifications", **Mark all read**, and a settings link (gear).
- A **held banner**: "Held during your focus block, 09:00–10:00: 6 messages, 2 mails", with a **Show** button.
- Group **Today**:
  - a mention with a quote;
  - a calendar **invitation with inline Accept / Maybe / Decline** and "you are free";
  - an approval ("€ 18,400 · due 14:00") with an **Open** button.
- Group **Earlier**: a doc comment reply, and "shared 2 files with you".

**Today's screen.** `ortus-core/web/src/components/ortus-notifications.ts`. It is a popover from the bell in the rail and polls every 30 s (`:220`).
- Calls: `GET /notifications`, `POST /notifications/read {ids}`, `PATCH /notifications/settings {dnd}` (`:228-240`).
- Server: `ortus-core/src/notify.rs:372-378`.
- UI: kind tabs All/Mentions/Approvals/Alerts with counts (`:272-290`), and a footer with quiet hours plus a DND switch (`:304-307`).

**The board RESTYLES the component and adds features.**

**Gaps**
- (a) Layout and visuals
  - Grouped Today/Earlier instead of kind tabs. The tabs are not shown: confirm keep or drop.
  - The quiet-hours/DND footer is not shown: confirm keep or drop.
  - The panel anchors to the top-bar bell, not the rail.
  - The board shows a person's name in bold plus the action text; today it shows an icon letter.
- (b) Missing UI
  - **Mark all read.** The server already accepts `{all: true}` (`notify.rs:376`); the UI has no button.
  - Inline action buttons: Accept/Maybe/Decline, Open.
  - The held banner with "Show".
  - A quoted message snippet.
- (c) Data that does not exist
  - **Action payloads:** `core_notifications` has no actions column (`notify.rs:21-33`). Inline RSVP needs the event id, plus a call to `POST /calendar/events/:event/rsvp` (exists) or `POST /mail/messages/:message/rsvp` (exists).
  - **Missing emitters:** `notify::add` is called only by calls, chat mentions/hooks, docs review, tasks and mail (`grep notify::add`).
    - **Calendar invitations** emit none.
    - **Drive "shared with you"** emits none.
    - **Doc comment replies** emit none.
  - **"You are free" on an invitation:** a free/busy lookup (`/calendar/free` exists).
  - **Held during focus:** calendar focus events exist (`X-ORTUS-KIND:focus`, `ortus-calendar/src/api.rs:223,339`), but notify has quiet hours and DND only. Nothing holds items, counts them per focus block, or releases them.
- (d) Owner decision: holding notifications during focus time is a behaviour change (it touches phone push via `ortus-core/src/push.rs`). Agree the rules.
- **E2E tests to move:** `ortus-core/web/e2e/notifications.spec.ts` ("the notification centre opens in …", "do not disturb is kept"); `notices.spec.ts` if the shell banner area moves; `a11y.spec.ts`.
- **Size:** **M** for the restyle, mark all read and grouping. **L** for inline actions, new emitters and focus holding.

---

### MailInbox

**Board.** Rail (this board shows only Today, Mail, Chat, Calendar, Drive; inconsistent with Main). Three columns:
- **Folders** (216 px): New mail, Inbox 12, **Needs you 4**, Sent, Drafts 2, Archive, then **Labels** with colour dots.
- **Messages** (340 px+): title "Inbox" and a **Filter** button. Rows show the sender, a **Guest** badge, the time or a "due 14:00" chip, the subject and a snippet ("€ 18,400 · needs your approval").
- **Reader** (460 px+): subject; **Done**, **Snooze**, ⋯ More; the sender with company ("Jonas Berg · Berg Structures"), "to you, Daniel Okafor · 11:42 · **signed**"; the body; PDF attachment cards with sizes; a one-line reply field ("Reply to Jonas and Daniel") with a Reply button.

**Today's screen.** `ortus-mail/web/src/inbox.ts` (1639 lines). Its parts:
- `FOLDERS` (`:17-27`): inbox, today, snoozed, scheduled, sent, drafts, archive, junk, trash.
- Tabs Important/Other/Feeds (`:29-33`, `:1321`).
- Catch-up card (`:1311`).
- Reader with snooze menu, archive and trash icons (`:1385-1394`).
- Quick reply textarea (`:1403-1406`).
- Agenda column (`:1241`).
- Invitation card with RSVP (`:1503`).
- Delivery status (`:1469`).
- Verified-sender mark (`:1434`).

API calls: JMAP at `/mail/web/jmap` (also `/mail/jmap/api`), `/mail/catch-up`, `/mail/labels`, `/mail/messages/:id/rsvp`, `/mail/web/save-to-drive`, `/mail/messages/:id/junk`, and `GET /calendar/events` for the agenda. **The board RESTYLES this screen** and changes its information architecture.

**Gaps**
- (a) Layout and visuals
  - Not shown, confirm keep or drop:
    - the tabs (Important/Other/Feeds);
    - the catch-up card;
    - the agenda column;
    - the folders Today, Snoozed, Scheduled, Junk, Trash;
    - the in-list search field (`:1228`).
  - Icon buttons become text buttons (Done, Snooze).
  - Attachments become cards with type badge and size.
  - Reply is a single-line input plus a text button (today: textarea and arrow).
- (b) Missing UI
  - A **"Needs you" folder** with a count.
  - A **Filter** button.
  - **Done** (today "archive"; it maps to `move("archive")`).
  - ⋯ More menu.
  - A **Guest** badge (external sender).
  - Due-time and amount chips in rows.
  - The sender's organisation.
  - "signed" in the header line.
- (c) Data that does not exist
  - **"Needs you" as a mailbox or filter:** nothing server-side. The closest is the catch-up query (unread `ortusCategory: important` addressed to me, or a waiting invite; `inbox.ts:1080,1094`). It needs a definition, e.g. "addressed to me and unanswered, or an approval or invite". The approval link from mail to a tasks/docs approval does not exist.
  - **"due 14:00" and "€ 18,400 · needs your approval" on a mail:** mail has no approval or due metadata. Approvals live in docs review and tasks.
  - **Guest / external:** compose knows `here` (colleague vs outside) from `GET /mail/people` (`compose.ts:921,961`), but list rows have no such flag. It can be derived client-side from the domains, or added as a JMAP property.
  - **Sender's company:** no contact-organisation lookup in mail. The People/contacts app (`ortus-calendar/src/contacts.rs`, `people_api.rs`) may hold it.
  - **"signed":** `ortusVerified` (DMARC pass or internal, `ortus-mail/src/jmap.rs:358-365`) exists and is shown as "verified sender". There is **no S/MIME or OpenPGP** support anywhere in `ortus-mail`. If "signed" means cryptographic signing, that is L.
- (d) Owner decisions
  - Is "signed" the same as DMARC-verified, or real S/MIME/PGP?
  - The definition of "Needs you".
  - Whether to drop tabs, catch-up, agenda and the extra folders.
- **E2E tests to move:** `ortus-mail/web/e2e/inbox.spec.ts` (8 tests: catch-up, tabs, thread, labels and search, archive, quick reply, live new mail, invitation card); `phone.spec.ts` (3); `app.spec.ts`; `a11y.spec.ts`; `compose.spec.ts` "snooze takes a thread away…".
- **Size: M** for the restyle and UI on existing data. **L** for "Needs you", approvals in mail, and crypto signing.

---

### MailCompose

**Board.** A **modal dialog** (760 px) over the inbox, not a page.
- Header: "New mail", "Draft saved 11:58", and "Close and keep draft".
- **To**: chips with remove buttons and an autocomplete listbox (initials, name, email, "City library team · outside").
- A **Cc** row with chips.
- Subject.
- A **formatting toolbar**: Bold, Italic, Bulleted list, Link, then **Attach from Drive** and **Attach a file**.
- A rich body.
- A Drive attachment row: "Area schedule · from Drive, **sent as a link they can view**", with remove.
- Footer: **Sign** and **Encrypt** checkboxes ("the city has no key yet"), **Send later**, **Send**.

**Today's screen.** `ortus-mail/web/src/compose.ts` (1072 lines), a full page at `/mail/compose`. It has:
- recipients with suggestions from `GET /mail/people` (`:721-735`) and an outside marker (`:921,961`);
- subject;
- a plain-text body sent as `textBody: text/plain` (`:670`);
- file attachments uploaded via `/mail/web/upload` (`:771-782`);
- a label plus a policy check `POST /mail/check` (`:715`);
- drafts saved as one writes (`:683-703`);
- send with undo (`UNDO_SECONDS = 10`, `:840`);
- **send later** (fixed "tomorrow" time, `:1000`; `EmailSubmission/set ortusSendAt`, `:824`);
- meeting-times insertion when the calendar is installed.

**The board RESTYLES compose** and moves it from a page into a dialog.

**Gaps**
- (a) Layout: a dialog instead of a page. The route `/mail/compose?draft=` and `?subject=` deep links (used by search commands, `ortus-search.ts:321`) must keep working. Close keeps the draft.
- (b) Missing UI
  - **Cc** (and Bcc): the UI has To only. The server builds Cc headers (`ortus-mail/src/jmap.rs:1414-1415`).
  - **Rich-text toolbar and HTML body:** the server accepts `htmlBody` (`jmap.rs:1394`). The client needs an editor and sanitising.
  - **Attach from Drive as a view link:** Drive has `POST /drive/items/:item/link` and public `/drive/links/:token`. Mail has no picker (chat has one: `ortus-chat/web/src/chat.ts:1673-1680`).
  - A Send later time picker (today one preset).
  - Not shown, confirm keep or drop: the label/policy-reason field and the meeting-times button.
- (c) Data that does not exist: **Sign / Encrypt.** There is no S/MIME or OpenPGP and no key directory ("the city has no key yet" implies recipient-key discovery). Only DKIM domain signing and opportunistic TLS exist (`send.rs:735`).
- (d) Owner decisions
  - **The mail crypto standard** (S/MIME vs OpenPGP vs neither), key custody, and whether it is a paid feature.
  - Whether HTML mail is allowed by policy (sovereignty and security posture).
- **E2E tests to move:** `ortus-mail/web/e2e/compose.spec.ts` (10 tests: opens in each locale, suggest/attach/send/undo, send later in Scheduled, label reason, draft from Drafts, no-calendar case, deep link from another app, no address); `phone.spec.ts` "Compose … fit the screen"; `a11y.spec.ts`.
- **Size: M** for dialog, Cc, Drive link and rich text. **L** if Sign/Encrypt is in scope.

---

### ChatRoom

**Board.** Rail, then:
- **Rooms** (248 px): "Chat" with a "New room or message" button; Rooms (#… with unread badge); Direct messages with **presence dots** (Online, Away).
- **Room** (420 px+): header "# harbour-library", topic plus "**7 people, 1 guest**", **Start call**, Room details (ⓘ).
- Messages: avatar, name, time, a **Guest** badge, an **inline image preview** with file name and size, **text reactions** ("Like · 3", "Agree · 2"), and a "3 replies" link.
- Composer: Attach, input, Send.
- **Thread** aside (300 px+): "Thread · 3 replies", close, the parent excerpt, replies, and a reply input.

**Today's screen.** `ortus-chat/web/src/chat.ts` (1819 lines). Room list, room, thread aside, reactions, decisions, turn-into-task, from-Drive file picker, invites/federation, E2E verification and recovery, and a call button.
- Its file comment says "board WebChat" (`:1-3`).
- Endpoints include: `GET /chat/rooms`, `GET /chat/rooms/:room`, `GET|POST /chat/rooms/:room/messages`, `GET /chat/messages/:message`, `POST /chat/messages/:message/reactions`, `POST /chat/rooms/:room/read`, `/chat/rooms/:room/typing`, `GET /chat/events` (SSE), `/chat/directory`, `/chat/policy`, `GET /calls/rooms/:room`.

**The board RESTYLES this screen.**

**Gaps**
- (a) Layout and visuals
  - The room header gains the topic line and member/guest count.
  - Reactions are text labels, not emoji (`REACTIONS = ["👍","❤️","🎉","✅"]`, `chat.ts:75`).
  - The call button is labelled "Start call" (today it is a link to `/calls?room=`, `chat.ts:1763`).
  - Not shown, confirm keep or drop:
    - the decision note;
    - turn into task;
    - the unverified-device warnings (`chat.ts:1751-1755`);
    - "Browse channels".
- (b) Missing UI
  - Presence dots.
  - The Guest badge.
  - An **inline image preview.** Today a file message is a link chip with an extension (`chat.ts:1613`).
  - The **Attach** button uploads a local file. Today there is only "from Drive", and none in E2E rooms (`chat.ts:1787`).
  - A Room details panel.
  - "N people, 1 guest" in the header.
- (c) Data that does not exist
  - **Presence:** not in the chat server. Typing exists, presence does not.
  - **Guests:** no guest concept in any repo (`grep -i guest` in core, chat, calls, mail returns nothing). "Outside" members exist only as **federated Matrix ids from partner servers** (`ortus-chat/src/api.rs:350-366`), which needs the room shared with partners.
  - **Direct file upload into a chat:** messages carry `file` = a Drive item id. An upload would need Drive upload into a "Chat files" folder (`/drive/uploads` exists) or chat-side blobs. Encrypted rooms need encrypted attachments (Matrix `EncryptedFile`).
  - **Image thumbnails:** `GET /drive/items/:item/thumbnail` exists. Shared-room access to it needs checking.
- (d) Owner decisions
  - **The guest model** (shared with ChatNewRoom and the call lobby): local guest accounts limited to one room, invited by mail, vs federation only.
  - Presence (privacy).
  - Labelled reactions vs emoji.
- **E2E tests to move:** `ortus-chat/web/e2e/chat.spec.ts` (4: two people talk and record a decision; rooms load failure; edit/delete dialog; new channel dialog focus); `phone.spec.ts`; `federation.spec.ts`; `alerts.spec.ts`; `a11y.spec.ts`.
- **Size:** **M** for the restyle, image preview from Drive thumbnails and header counts. **L** for presence, guests and local upload.

---

### ChatNewRoom

**Board.** Dialog (560 px) "Start a conversation" with tabs **New room** / **Direct message**:
- Name and Topic (optional).
- **Who can join**:
  - Private: "Only people you invite";
  - Everyone at Lumen Studio: "Members can find and join it; guests can't".
- An **End-to-end encrypted** checkbox ("the server can't read it; can't be turned off later").
- **Invite people**: chips for colleagues and an **external email marked "guest"**, a "Name or email" input, and the note "Guests from outside Lumen Studio see only this room. They get an invitation by mail."
- Cancel / Create room.

**Today's screen.** The `creating` dialog in `ortus-chat/web/src/chat.ts:1633-1645`, with separate dialogs for "newChannel" and "newDirect". It has Name, Topic, a "private channel" checkbox, and a members text field (space or comma separated addresses). Submit is `POST /chat/rooms {kind, name, topic, members, encrypted}` (`chat.ts:1490-1497`; server `ortus-chat/src/api.rs:1217`).

**The board RESTYLES the dialog** and merges the two dialogs into tabs.

**Gaps**
- (a) Layout: tabs, a radio fieldset instead of a checkbox, chips instead of a free-text field.
- (b) Missing UI
  - People autocomplete with chips. Reuse the mail compose recipient pattern, or `/people`.
  - **An E2E checkbox.** `createRoom` reads `form.elements.encrypted` (`chat.ts:1492`), but the dialog renders no input named `encrypted`. Today encrypted rooms are created only through the API (`ortus-chat/web/e2e/e2e.spec.ts:26`) after the admin policy `encryptedRooms` is on (`ortus-chat/src/policy.rs:77`). The checkbox must show only when the policy allows it.
  - "Everyone at <org>" wording needs the org name (see Main).
- (c) Data that does not exist: **guest invite by email** (no guest accounts and no mail invitation into a room). Server-side, `outside` accepts only `@user:server` Matrix ids on federated rooms (`ortus-chat/src/api.rs:356-366`).
- (d) Owner decision: the guest model (as in ChatRoom).
- **E2E tests to move:** `ortus-chat/web/e2e/chat.spec.ts` ("the new channel dialog takes focus, closes with Escape and gives focus back"); `e2e.spec.ts` (if E2E creation moves to the UI); `federation.spec.ts`.
- **Size: M** without guests. **L** with mail-invited guests.

---

### ChatVerify

**Board.** Dialog (560 px) "Verify Jonas Berg's phone".
- Explanation: compare in person or on a call.
- The two devices: "Your laptop · Firefox, Kraków" and "Jonas's iPhone · added Tuesday".
- **Seven numbered words** in a 4-column grid (harbour, lantern, copper, …).
- A warning: "Never compare in chat or by mail".
- Buttons: **They don't match** / **They match**.

**Today's screen.** The verification dialogs in `ortus-chat/web/src/chat.ts:1235-1290` (request, accept, QR show/scan, emoji). Protocol: `ortus-chat/web/src/verify.ts` (Matrix `m.sas.v1`, 64 `EMOJI`, `:16-22`); exchange over `POST /chat/verification`; QR in `qr.ts` / `qrscan.ts`.

**The board RESTYLES the dialog**, and changes how the short authentication string (SAS) is shown.

**Gaps**
- (a) Layout: one focused dialog; a numbered grid; device context lines.
- (b) Missing UI
  - Device descriptions (browser plus place; "added Tuesday").
  - Not shown, confirm keep or drop: the QR show/scan path (`scan.spec.ts` covers it).
- (c) Data
  - **Words are not part of Matrix SAS.** The spec has emoji (with fixed English names) or decimals. Seven custom words would break interop with other Matrix clients (federation, Element) unless they are the spec's emoji names (e.g. "Dog", "Cat"), not a new word list.
  - **"Kraków":** the device's location needs GeoIP on sign-in or device registration. There is none today.
  - "added Tuesday" needs the device creation time. Check `/chat/devices/:device`.
- (d) Owner decisions
  - **Words vs Matrix emoji** (interop and security review).
  - Showing an approximate device location (privacy).
- **E2E tests to move:** `ortus-chat/web/e2e/verify.spec.ts` ("two browsers of one person verify each other by emoji"; "a device given the room key and then hidden…"); `scan.spec.ts` (2); `recovery.spec.ts` and `escrow.spec.ts` only if those dialogs are restyled too.
- **Size: S** with emoji names. **M** with device descriptions. **L** with a custom word list or GeoIP.

---

### CallLobby

**Board.** Rail (Calls current). Header: "15:00–15:45 · starts in 3 min" and "Client review, Harbour Library" (an **event**). Then:
- **Preview** (520 px+): own camera preview (initials), "Maja Nowak (you)", a **microphone level meter**, and mic/camera toggle buttons.
- **Devices and joining** (340 px+):
  - **Camera**, **Microphone** and **Speaker** selects;
  - **Blur my background**;
  - avatars of who is in ("Daniel, Sofia and Anna are in"), including an external "Anna Lis, city library";
  - **Join now** and **Join without camera**;
  - a guest link "lumen.ortus.cc/call/harbour-review" with **Copy guest link**, and the note "Guests wait in the lobby until someone lets them in."

**Today's screen.**
- `ortus-calls/web/src/call.ts`. The pre-join state is a single Join/Start button with error notes (`:997-1004`). `join()` calls `getUserMedia` with default devices (`:593-610`), then `POST /calls/rooms/:room/join`. Room info comes from `GET /calls/rooms/:room` (`:581`).
- `ortus-calls/web/src/home.ts`: `/calls` lists live calls (`GET /calls/live`) and rooms to start a call in.

**The board ADDS a new lobby screen** before `call.ts`'s in-call view.

**Gaps**
- (a) Layout: a 2-pane pre-join page. Today it is one button.
- (b) Missing UI
  - Local preview before joining.
  - A mic level meter: an AnalyserNode already exists for speaking detection (`call.ts:723-739`), so reuse it.
  - `enumerateDevices` selects and `setSinkId` for the speaker: none today.
  - Join without camera: partly automatic as a fallback (`:598-604`).
  - Who is already in: `call.sessions` is available from `GET /calls/rooms/:room`.
- (c) Data that does not exist
  - **A call bound to a calendar event** (title and time): calls belong to chat rooms only. Events have no call link.
  - **Guest links and lobby admission:** no guest concept, no public call route, no waiting state, no admit action. `/calls/sessions/:session/actions` exists but is for tasks from the call. It needs an unauthenticated join path, guest identity, a lobby queue and an admit/deny API.
  - **Background blur:** client-only, but needs a segmentation model (e.g. MediaPipe/TF.js) as a bundled asset.
- (d) Owner decisions
  - **The guest model** for calls (security, abuse, sovereignty).
  - Background blur: model licence and bundle size (Apache/MIT only).
  - Should every event get a call room automatically?
- **E2E tests to move:** `ortus-calls/web/e2e/call.spec.ts` ("two people meet in a room's call": the join step changes); `app.spec.ts` ("the call screen opens in …"); `home.spec.ts`; `phone.spec.ts`; `a11y.spec.ts`.
- **Size:** **M** for the lobby with preview, devices and meter. **L** for event binding and guest links/lobby.

---

### CallActive

**Board.** Full-bleed (no rail). Header:
- the title;
- an elapsed **timer** "18:42";
- an **"End-to-end encrypted"** badge;
- a **Recording** indicator.

Then:
- the main stage "Daniel Okafor's screen";
- a strip of 6 participants: "Daniel, speaking", "Maja (you)", "Sofia, muted", "Anna Lis", **"Jonas (guest)"**, "Piotr Wójcik";
- a glass control bar: Mute, Camera, Share screen, Raise hand, **Chat**, **People, 6**, **Stop recording**, **Leave**;
- an aside **"Chat in this call"** with messages and a "Message everyone" input.

**Today's screen.** `ortus-calls/web/src/call.ts`. It has:
- a stage with the shared screen (`:927-932`);
- tiles with speaking, hand and muted states (`:900-915`);
- controls: mute, camera, share (screen or a Docs document, `:753-761, :985-994`), hand, leave;
- a **live notes** panel plus **actions to tasks** (`:937-955`).

Endpoints: `/calls/sessions/:session/state|offer|notes|actions|leave`. Media goes through one `RTCPeerConnection` to an SFU (`ortus-calls/src/node.rs`), with TURN (`turn.rs`).

**The board RESTYLES the in-call view.**

**Gaps**
- (a) Layout and visuals
  - No rail (immersive).
  - The participant strip sits under the stage; today tiles are in an aside.
  - Glass pill controls.
  - The notes panel is replaced by call chat. **Live notes and actions are not shown: confirm keep or drop.**
- (b) Missing UI
  - Elapsed timer: `joinedAt` and call start are available.
  - A Chat toggle and in-call chat. It could post to the room's chat (`POST /chat/rooms/:room/messages`), since calls are room-based.
  - A People panel.
  - Recording controls.
  - E2E badge.
  - Guest label.
- (c) Data that does not exist
  - **E2E media:** the server refuses calls in encrypted rooms ("Calls are not end to end yet", `ortus-calls/src/api.rs:137-141`). The client has no insertable streams or `RTCRtpScriptTransform`. The badge cannot be shown truthfully today.
  - **Recording:** none in the server or the SFU (`grep -i record` finds only audit). It needs SFU-side mixing or a recorder client, storage into Drive, consent notices and retention.
  - **Guests:** as in CallLobby.
- (d) Owner decisions
  - **Recording vs E2EE.** The two conflict: a server recorder cannot record E2E media.
  - Recording consent and legal notices.
  - Whether call chat is the room chat or ephemeral.
  - Keeping notes and actions.
- **E2E tests to move:** `ortus-calls/web/e2e/call.spec.ts`; `phone.spec.ts` ("the call fills the screen with its controls at the bottom"); `a11y.spec.ts`.
- **Size:** **M** for the restyle, chat panel, timer and people panel. **L** for E2E media and recording, each on its own.

---

### Shared

**Where the shell lives.** The pieces live in `ortus-core/web/src/components/`:
- `ortus-shell.ts`: the rail `nav` (`:475-558`), the app routing `screen()` (`:574-620`), the phone bottom bar under 720 px (`:282-332`), the account and language popovers, and `<ortus-search>` mounted globally (`:563`).
- `ortus-notifications.ts`: the bell plus its popover, mounted in the rail (`:497`).
- `ortus-avatar.ts`, `ortus-app-switcher.ts` (`/apps`), `ortus-search.ts` (⌘K).

Tokens are in `ortus-core/web/src/styles.css`. App clients import the shared kit as `ortus-kit` (`ortus-core/web/src/kit.ts`) and are loaded from `/assets/apps/<id>/app.js` (`ortus-shell.ts:605-611`).

**Rail.**
- The board rail is 72 px and **icon-only** (44 px squares, active `#1a1d29`, inactive `#6b7182`), with a multi-colour logo.
- Today's rail is 68 px with **labelled items, coloured app tiles** (`APP_ICONS`/`tileTints`) and an accent-coloured logo tile (`:68-136`).
- The board shows no "All apps", language, admin item or account button in the rail. Confirm where they go: probably the avatar menu in the top bar.
- The app set differs between boards:
  - Main/Search: Today, Mail, Chat, Calls, Calendar, Drive, People;
  - MailInbox: no Calls or People;
  - none show Docs or Tasks.
- Today the rail shows the first `RAIL_APPS = 6` installed apps (`:22`). Decide the rule.
- Icon-only items need tooltips and accessible names. Today's labels satisfy shell.spec's RTL and translation checks.

**Top bar (new).**
- A glass header appears on Main and Search only, holding: org name and date, the ⌘K trigger button, the bell, and the avatar.
- Decide whether the top bar is shell-wide or per-screen. Mail, Chat and Calls boards have no top bar, so on those screens the bell and avatar have no home.
- Moving the bell and avatar out of the rail changes the phone bottom bar (`:282-332`).

**Command bar trigger.** Today ⌘K is keyboard only, plus `show()` (`ortus-search.ts:284`). The board adds a visible "Search, or run a command ⌘K" button. Split `ortus-search.ts` into a command bar (dialog) and a Search page (`/search` route in `screen()`).

**Glass panels and modals.**
- Make a shared style for: translucent fill, 1 px `rgba(255,255,255,.07)` border, inset highlight and shadow. Add it to `ortus-kit`/styles as tokens, e.g. `--ortus-glass`, `--ortus-glass-line`, `--ortus-glass-shadow`.
- Modal backdrops dim and blur the page. The boards fake this with a blurred copy; in production it is `::backdrop { backdrop-filter: blur(2px) }`. Note: `ortus-core/web/src/styles.css` honours reduced motion, but has no reduced-transparency rule.

**Cross-board server themes.** These are the L items:
1. **Guests.** ChatRoom, ChatNewRoom, CallLobby and CallActive need them, and MailInbox shows a "Guest" sender badge. No guest model exists anywhere.
2. **Presence** (Command, ChatRoom): none exists.
3. **Unified "needs you" and recents across apps** (Main): this breaks the per-app Today card contract.
4. **Calls bound to calendar events** (Main "Join call", CallLobby).
5. **Notification actions, emitters and focus holding** (Notifications).
6. **Search totals, facets and date filters** (Search).
7. **Crypto:** E2E calls, S/MIME/PGP mail, words-based SAS.

**Owner decisions to collect:**
- "Ortus suggests" (AI or template; paid?);
- the guest model;
- presence;
- recording vs E2EE;
- background-blur model licence;
- words vs Matrix emoji for verification;
- the mail crypto standard and HTML mail;
- notification holding during focus;
- whether Today stays app-extensible;
- the rail app set and the home for language, admin and All apps;
- what happens to the features the boards leave out:
  - mail tabs, catch-up, agenda, Junk/Trash/Snoozed/Scheduled folders;
  - chat decisions and tasks;
  - call live notes and actions;
  - QR verification;
  - notification kind tabs and the DND footer.

**Tests.** Every core and app spec suite runs each screen in every locale (including RTL), at phone width (≤720 px, 320 px reflow), and under axe in light and dark (`shell.spec.ts`, each repo's `a11y.spec.ts` and `phone.spec.ts`). So no "S" restyle is free of test updates. `shell.spec.ts` (16 tests) also asserts the rail structure and the keyboard order (skip link, account menu). `first-day.spec.ts` takes screenshots "for comparing with the boards", so its baselines need regenerating.
