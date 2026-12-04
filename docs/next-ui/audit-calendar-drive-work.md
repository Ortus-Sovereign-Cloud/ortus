# Ortus Next UI audit: calendar, drive, docs, people, approvals, tasks

Scope: 9 boards in `~/git/ORTUS-NEXT-UI-design.local/published/project/`. The sample names and numbers are fake. The structure they imply (fields, controls) counts as design intent.
Read-only audit, 2026-12-04. Line numbers come from a direct `grep -n` on the file.

Facts that apply to several boards:
- **No guest concept anywhere.** `Role` is `Member | Admin | Owner` (`ortus-core/src/auth/accounts.rs:106`). `core_users.expires_at` exists only for demo accounts (`accounts.rs:178`). No server crate contains the word "guest". Drive's outside sharing is view-only: the `driveShare` route says "someone outside who gets a view link". People, ShareDialog, EventNew and Drive all show "Guest" badges, and People shows "14 members, 3 guests". Guests are therefore a cross-cutting product decision plus server work.
- **No presence or status.** Nothing stores "available / on site / in focus / away". Presence exists only inside a docs editing session (Yjs awareness, `ortus-docs/web/src/sync.ts:54`). Several boards show status dots or "focus until 16:00".
- **Calls are tied to chat rooms.** "Rooms are chat's: only people in a room see or join its call" (`ortus-calls/src/api.rs:1-4`). No route creates an ad-hoc meeting link. Routes are `/calls/rooms/:room`, `/calls/rooms/:room/join`, and so on (`api.rs:640-700`). So "Join" and "Add a call link" on a calendar event need a design decision (make a chat room per event?).
- **The shell rail is out of scope.** Every board draws the 72 px app rail, which `ortus-shell.ts` already provides (`:475`). The colours already match the tokens in `ortus-core/web/src/styles.css:8-23`. Restyle effort is therefore mostly spacing, radius and type scale, not the palette.
- **Boards are desktop only (1440×900).** Most current screens have a phone layout covered by `phone.spec.ts` (tasks: `board.spec.ts:85`; Approvals has no phone test). Phone behaviour has to be kept or redesigned for each board.

---

### Calendar (Calendar.dc.html: day as a timeline)

**What it shows**
- Header: the date as H1 ("Wednesday, 2 December"), a summary line ("3 meetings · 2 h 15 min of focus left"), and a Day/Week/Month segmented control.
- Main area: an agenda-style timeline, not a proportional hour grid. Each row has a time label and a tinted card: title, kind · duration, extra lines (people count, room, "Agenda attached"), and a state ("Done"). A red "Now, 13:52" marker sits between rows.
- Free gaps appear as their own card: "Free for 1 hour. Ortus keeps it quiet: no notifications but calls". A call card has a "Join" link.
- Right aside: "This week" mini week strip, a "Load this week" bar (11 h meetings · 9 h focus · 20 h free), and a "Colours mean" legend. Colour is by kind: calls/meetings accent, focus lime, approvals/deadlines orange, team rooms teal.

**Current screen:** `ortus-calendar/web/src/calendar.ts`, element `ortus-calendar-week` (`:156`), with `view` = day/week/month (`:59`, `:733`). The day view is the same proportional grid as the week (`HOUR_PX=64`, `FIRST_HOUR=8`, `:25-26`; `renderDays` `:1270`, one column when day at `:1272`).
APIs: `GET /calendar/calendars`, `GET /calendar/events?from&to` (`calendar.ts:828-845`), `POST/PUT/DELETE /calendar/events`, `POST /calendar/events/:id/rsvp`. Routes are in `ortus-calendar/src/api.rs:877-887`.
**Verdict: REPLACES the day view** (new agenda renderer). The week and month renderers stay.

**Gaps**
- (a) Layout and visuals:
  - Agenda rows replace the hour grid.
  - Event colour is by kind. Today it is by calendar (`color(calendar)` `:884`).
  - Tinted cards with a status pill; explicit free-gap cards.
  - A right aside replaces today's left side panel (mini month + calendars, `renderSide` `:1191`).
- (b) UI features:
  - The summary line (meetings count, focus left).
  - Free-gap detection.
  - "Done" state on past events.
  - The week load bar and the legend.
  - The "Join" action.
  - The mini week strip.
  - All of these can be computed client-side from `/calendar/events` except Join.
- (c) Data and server:
  - **Event kind.** Only `focus` exists, stored as `X-ORTUS-KIND:focus` (`api.rs:223`, `:339-340`). Meeting, deadline and room kinds need the API to accept a `kind` string. This is a small server change.
  - **Cross-app items.** "Invoice approval" (an approval) and "Competition deadline" (a task) appear in the calendar. No aggregation exists. Tasks has `GET /tasks/mine` and docs has `GET /docs/reviews/mine`, so the client could merge them, or the server could add a feed.
  - **Call link on events.** Not stored; see the cross-cutting note on calls. The attendee count can be derived from `CalEvent.attendees` (`calendar.ts:51`).
  - **"Keeps it quiet: no notifications but calls".** Quiet hours and DND are user settings only (`ortus-core/src/notify.rs:321-343`). Nothing ties them to calendar free or focus time, and calls have no exception.
- (d) Owner decisions:
  - Colour by kind vs by calendar (the CalendarWeek board still has per-calendar colours).
  - Whether approvals and tasks show in the calendar.
  - Auto-quiet during focus and free time.
  - Week = 7 days? Today the week is Mon–Fri (`:823`, `:1272`), while the boards show 7.

**E2E to move:**
- `ortus-calendar/web/e2e/calendar.spec.ts:169` ("the month and a day")
- `phone.spec.ts:35` (a day on a phone)
- `today.spec.ts:6`
- `a11y.spec.ts:13`
- `app.spec.ts:22`

**Size: L.** The UI alone is M. Event kind, cross-app items, call link and focus quiet are server work.

---

### CalendarWeek (CalendarWeek.dc.html)

**What it shows**
- Left aside: a "New event" button, a December mini-month, a "Calendars" fieldset with checkboxes (Mine, two project calendars in teal, Studio leave unchecked), and the "This week" load bar.
- Main area: H1 with the range "30 Nov – 6 Dec", ‹ › buttons, and Day/Week/Month.
- A 7-day grid (`52px repeat(7, 1fr)`) from 09:00 to 18:00 with coloured blocks (Focus, stand-up, Wola sync, Invoice due, Client review, Site visit, Competition deadline, Studio drinks) and a "Now 13:52" line.

**Current screen:** the same `ortus-calendar-week` in week view. Mini month and calendar toggles already exist (`renderSide` `:1191-1268`, hidden set stored in `localStorage` `:766`). Prev/next/today exist (`renderTop` `:1142`). The now line exists (`:1309`). APIs are as for Calendar.
**Verdict: RESTYLES** the existing week view.

**Gaps**
- (a) Layout and visuals:
  - 7 days instead of 5 (`range()` `:823`, `count` `:1272`). This is a one-line change, but `/calendar/events` allows at most 62 days, so it is fine.
  - Hours 09–18 vs `FIRST_HOUR=8`.
  - Event block style: kind colour, two-line title + room.
  - There is no "Today" button on the board; the current one is at `:1166`.
- (b) UI features: the "This week" load summary (client-side). Deadline-style point events ("Invoice due", "Competition deadline") need the event kind.
- (c) Data and server:
  - **Shared or project calendars.** "Harbour Library" and "Wola Courtyards" read as team calendars. `cal_calendars` is per user only (`ortus-calendar/src/store.rs:16-24`) and has no sharing. Today a user can only add their own calendars (`POST /calendar/calendars`).
  - **Leave calendar.** "Studio leave" implies an org-wide leave calendar; no source for it exists.
  - **Event kind:** see Calendar.
- (d) Owner decisions:
  - Shared team or project calendars, and the leave calendar. This is the biggest one here.
  - The 7-day week.
  - Whether to drop the current "quick" button and the phone side-panel toggle.

**E2E to move:**
- `calendar.spec.ts:95` (the week with events, repeats and the time now)
- `calendar.spec.ts:155`
- `phone.spec.ts:35`
- `a11y.spec.ts:13`

**Size: S** for the restyle with 7 days. **L** if shared and project calendars plus the leave calendar are in scope.

---

### EventNew (EventNew.dc.html: new event with free times)

**What it shows**
- A modal form:
  - Title
  - Kind radio: Meeting / Focus / Deadline / Room
  - Date, From, To, Location
  - People as chips (one marked "guest") with remove buttons, plus an "Add people" input
- A "Find a time · all three free" section with pressed-state slot buttons across days (Thu 10:00, Thu 14:30, Fri 09:00).
- An "Add a call link" checkbox, a "Remind" select ("1 hour before, with travel"), and a Description field.
- Buttons: Cancel, "Save and invite". Close ×.

**Current screen:** the `dialog.editor` in `calendar.ts` (`renderEditor` `:1380`).
- Fields today: title, date, starts/ends, all-day, focus, private, calendar, repeat, attendees (comma text, `:1478-1481`), location, description.
- "Times that work" buttons come from `GET /calendar/free?people&from&to&minutes&limit=6` (`findTimes` `:982-1011`). The search covers only the chosen date, 08:00–18:00.
- Save goes through `POST /calendar/events` or `PUT /calendar/events/:id` (`:1057-1058`).

**Verdict: RESTYLES and extends** the existing editor.

**Gaps**
- (a) Layout and visuals: a wider modal with a 3-column date/from/to row, the kind radio group, the people chip field, and slot buttons with `aria-pressed`.
- (b) UI features:
  - The people chip input with directory autocomplete; today it is plain comma-separated text.
  - A "guest" badge for outside addresses.
  - Free-time search across several days: the server already allows ranges up to 31 days (`api.rs:796`), so this is client only.
  - The section title "all N free".
  - A selected-slot state.
- (c) Data and server:
  - **Reminders.** `addEvent` takes no reminder field (`api.rs:882`). VALARM is only parsed or stripped in scheduling (`schedule.rs:232-247`, `:431`). No alarm delivery exists in ortus-calendar or in core `jobs.rs`.
  - **"With travel".** No travel time exists.
  - **"Add a call link".** Calls only work in chat rooms (see the cross-cutting note), and outside guests cannot join.
  - **Kind beyond focus:** see Calendar.
- (d) Owner decisions:
  - The board drops **repeat, private, all-day and the calendar picker**. Keep them, perhaps behind "More"?
  - What a "Room" event is (a room booking? a chat room?).
  - Reminder with travel time.
  - How guests join a call.

**E2E to move:**
- `calendar.spec.ts:121` (a new event with a colleague takes a time that works)
- `calendar.spec.ts:155`
- `calendar.spec.ts:187` (offered times, which use polls: `ortus-calendar/src/polls.rs:292-294`, not on the board)
- `phone.spec.ts:113`

**Size: M** for the UI on existing data (chips, multi-day free times). **L** with reminders, the call link and kinds.

---

### Drive (Drive.dc.html)

**What it shows**
- Left nav "Folders": My files, Shared with me, then a project folder tree (Harbour Library › Drawings, Renders; Wola Courtyards), then Trash. A storage meter shows "4.2 GB of 120 GB".
- Main area:
  - A breadcrumb and an H1 with the folder name.
  - Buttons: New, Upload, Share.
  - A table with Name (type badge + "Shared" / "Guest can edit" chips), Owner, Modified and Size; a selected row.
  - A dashed drop zone: "Drop files here … or choose files".

**Current screen:** `ortus-drive/web/src/drive.ts`, element `ortus-drive-home` (`:82`).
- Left nav sections come from `SECTIONS` (`:30`): mine, shared, recent, starred, email, trash.
- Quota bar (`:835-842`), crumbs (`:846`), list/grid toggle (`:854`), "Share folder" button (`:859`).
- Table columns are Name / Owner / Modified / **Access** (`:901-907`).
- A detail aside for the selected file (`renderDetail`), a whole-body drop target (`:816`), an upload progress toast, and a suggested-files strip.

APIs, all present (routes in `ortus-drive/src/api.rs` and `share.rs`):
- `GET /drive/items?parent=`, `/drive/special?which=`, `/drive/shared`, `/drive/quota`
- `POST /drive/folders`, `/drive/uploads` (parts and finish)
- `PATCH`/`DELETE /drive/items/:id`, `/drive/items/:id/shares`

**Verdict: RESTYLES** the existing screen.

**Gaps**
- (a) Layout and visuals:
  - A Size column instead of Access. Access becomes inline chips after the name ("Shared", "Guest can edit").
  - New / Upload / Share in the header; today Upload and "+" sit in the side panel.
  - A visible drop zone at the end of the list.
  - No detail aside on the board; the selected row is just highlighted.
- (b) UI features:
  - **Folder tree in the side nav.** Today the nav has fixed sections only, and folders are reached via crumbs.
  - **"New" menu.** Today only a new-folder dialog exists. Creating a doc is possible through `POST /docs/documents {parent,name}` (`ortus-docs/src/api.rs`), but Drive does not offer it.
  - **Folder item count** ("12 files").
- (c) Data and server:
  - The folder child count is missing from `item_json` (`api.rs:120-143`; it has `size` but no count). This is a small server addition or N extra calls.
  - The "Sheet" file type implies a spreadsheet app. None of the `~/git/ortus-*` repos has one.
  - "Guest can edit": outside people can only view today (see the cross-cutting note).
- (d) Owner decisions:
  - The board drops recent, starred, "from email", the grid view, the suggested strip and the file detail card. Keep them?
  - Spreadsheets.
  - Guest edit rights.

**E2E to move:**
- `ortus-drive/web/e2e/drive.spec.ts:18` (folders and uploads)
- `drive.spec.ts:42`
- `drive.spec.ts:90` (trash)
- `phone.spec.ts:29`
- `today.spec.ts:6`
- `a11y.spec.ts:13`
- `app.spec.ts:13`

**Size: M** (restyle plus folder tree, New menu and count). It becomes L only if guests or spreadsheets come in.

---

### ShareDialog (ShareDialog.dc.html)

**What it shows**
- A modal titled "Share Harbour Library / Drawings".
- An "Add people or groups" combobox with a suggestions listbox (a person with their role, a group with a member count).
- "People with access": the owner, a member with a role `<select>` (Can edit / Can view), and a guest "outside the studio · domain" with a role select.
- An "Anyone with the link" switch with an Expires date and a Password field, plus the note "Every open is in the folder's activity".
- A "Notify people" checkbox, and Copy link / Done buttons.

**Current screen:** the share dialog in `ortus-drive/web/src/viewer.ts` (`renderShare` `:547`). It opens via `/drive?file=…&share=1`, from Drive and the Docs editor.
- It has: an email input + role select + Add (`:560`), and a list of people, groups and outside people with a remove button.
- Link box: copy, expiry date, password, block downloads (`:588`), stop link, and an "opened N times" counter (`:599`).
- Label select (`setLabel` `:479`), and the reason field when the label policy needs one.

APIs:
- `GET`/`POST /drive/items/:id/shares`. Re-posting replaces the role, because the insert deletes the old person or group share first (`ortus-drive/src/share.rs:268-275`).
- `POST /drive/items/:id/link`, `PATCH`/`DELETE /drive/shares/:id`, `PUT /drive/items/:id/label`.

**Verdict: RESTYLES** the existing dialog.

**Gaps**
- (a) Layout and visuals: a switch for the link instead of "Make link / Stop link", and an inline role `<select>` per row instead of a text role + remove.
- (b) UI features:
  - **Typeahead suggestions** for people and groups. Today the input is `type="email"` only. The API accepts `{group}`, but the UI cannot add a group.
  - **Inline role change.** The server already supports it by re-posting.
  - "Copy link" in the footer.
  - The guest row subtitle with the domain. The server already records the domain in its audit meta (`share.rs:426`).
  - Data sources: `GET /people/directory?q=` and `/people/groups` exist (`ortus-calendar/src/people_api.rs:430-437`).
- (c) Data and server:
  - **"Notify people".** Sharing sends no notification or mail; `share.rs` and `api.rs` never call notify or mail.
  - **"Every open is in the folder's activity".** Only an `opened` counter exists (`share.rs:39`). Each open only increments that counter (`public.rs:147`). There is no per-open log and no folder activity endpoint.
  - **Guest "Can edit":** see the cross-cutting note.
- (d) Owner decisions:
  - The board drops the **label policy and reason field, the "comment" role, and block downloads**. These are compliance features. Keep them, perhaps in an "Advanced" disclosure?
  - Notify-on-share by default.
  - The folder activity feed.

**E2E to move:**
- `ortus-drive/web/e2e/drive.spec.ts:52` (sharing follows the label; the link opens without an account)
- `phone.spec.ts:29` (sharing on a phone)
- `a11y.spec.ts:13`
- The docs editor's Share button goes through the same dialog.

**Size: M** for typeahead, inline roles and the switch. **L** with notify-on-share, the per-open activity log and guest edit.

---

### DocEditor (DocEditor.dc.html: document with comments)

**What it shows**
- Header:
  - A breadcrumb link to the folder ("Wola Courtyards /") and the doc title.
  - A "Saved" status.
  - Presence avatars labelled "is editing" or "is viewing".
  - "Version history" and "Share" buttons.
- Formatting toolbar: block style select, Bold, Italic, Bulleted list, Insert table, Comment.
- An article with H1, paragraphs, a highlighted commented passage (`<mark>`) and a table.
- Right "Comments" aside: a thread with the quote, two comments, a Reply input and Resolve/Reply buttons. A second thread anchored to "Table: Areas" is collapsed to "1 reply".

**Current screen:** `ortus-docs/web/src/editor.ts`, element `ortus-docs-editor` (`:54`).
- Header (`:747-763`): back, name input, a path + saved/saving line (`:751`), label chip, state chip, presence avatars "hereNow" (`:756`), mode select (editing/suggesting/viewing), send for approval / withdraw / publish must-read, and Share (`:763`, which opens the Drive share dialog).
- Toolbar (`:765-780`): style, bold, italic, table, +row, comment, suggest toggle, Word download, PDF, and a phone notes toggle.
- Notes aside (`:785-815`): new comment with "assign to", suggestion cards (accept/reject), threads with reply and resolve.

APIs: `/docs/documents/:doc` and `/updates`, `/events`, `/presence`, `/comments`, `/comments/:thread/resolve`, `/versions`, `/reviews` (`ortus-docs/src/api.rs`).

**Verdict: RESTYLES** the existing editor.

**Gaps**
- (a) Layout and visuals:
  - A breadcrumb with a folder link instead of the back button and path text.
  - A "Saved" pill.
  - A cleaner toolbar; the board has no Word, PDF, +row or suggest buttons.
  - Comment cards that show the quote first, and collapsed threads ("1 reply").
- (b) UI features:
  - **Bulleted list button.** The schema has lists (`schema.ts`, `addListNodes`), but the toolbar has no list command.
  - **Version history UI.** `GET`/`POST /docs/documents/:doc/versions` exists, but the editor has no versions panel (`grep versions editor.ts` finds nothing).
  - **Editing vs viewing per person.** Awareness state carries only name and colour (`editor.ts:535`). Each client's mode would have to be added to the awareness state; this is client only.
  - Thread collapse.
  - Comments anchored to a table or node. Today comments use a quote or text mark.
- (c) Data and server: none needed. Versions, presence and comments all exist.
- (d) Owner decisions: the board drops **suggest mode, send for approval / withdraw, publish must-read, Word/PDF export, the label chip and "assign to" on comments**. These are V1 features covered by tests and must stay somewhere; an overflow menu is likely.

**E2E to move:**
- `ortus-docs/web/e2e/editor.spec.ts:12`
- `editor.spec.ts:31`
- `editor.spec.ts:39` (live change, suggestion accepted)
- `editor.spec.ts:67` (a comment on a passage)
- `editor.spec.ts:81` (sent for approval)
- `word.spec.ts:7`
- `embedded.spec.ts:6`
- `phone.spec.ts:25`
- `a11y.spec.ts:13`
- `app.spec.ts:13`

**Size: S–M.** The restyle is S. The version history panel, list button and thread collapse make it M. No server work.

---

### People (People.dc.html: directory and profile)

**What it shows**
- Left section:
  - H1 "People" with the subtitle "Lumen Studio · 14 members, 3 guests".
  - A search box ("by name, role or project").
  - A filter group: Everyone / Studio / Guests / Groups.
  - A person list: avatar with a status dot, name, "Guest" badge, role/title · local time or status ("on site", "focus until 16:00", "away"), and a legend for the status colours.
- Right profile aside:
  - Avatar, name, title + project, and status ("On site until 15:30").
  - Message / Call / Schedule buttons.
  - A `dl` with Email, Phone, Projects and Local time + city.
  - "Rooms you share" (chat rooms with member counts) and "Files shared with you".

**Current screen:** `ortus-calendar/web/src/people.ts`, element `ortus-people-app` (`:52`). It is served at `/people` by the **calendar app**, not by ortus-core. Core only lists `/people` as a known app path (`ortus-core/src/web.rs:185`) and serves photos (`ortus-core/src/auth/photos.rs:410-419`).
- Sections: organisation, groups, contacts (`:29`, `:478-493`), with search.
- Contacts CRUD dialog. A "mail to" button per person (`:474`).
- No profile pane.

APIs:
- `GET /people/directory?q&group`, `GET /people/groups`, `GET/POST/PUT/DELETE /people/contacts` (`ortus-calendar/src/people_api.rs:428-470`).
- The directory row is only `{name, email, groups}` (`people.ts:7-11`; `ortus-core/src/people.rs` `Person {id,name,email}`).

**Verdict: REPLACES / ADDS** a new list + profile layout. The current section nav becomes a filter group, and personal contacts are absent from the board.

**Gaps**
- (a) Layout and visuals: a two-pane list + profile; status dots on avatars; a filter group instead of a section nav.
- (b) UI features:
  - The profile pane.
  - Message / Call / Schedule actions. These link to chat DM, calls and the EventNew prefill.
  - "Rooms you share": client join over `GET /chat/rooms`, if members are returned.
  - "Files shared with you": filter `GET /drive/shared` by owner, client side.
  - The Guests filter.
- (c) Data and server:
  - **Profile fields:** job title, phone, projects, city and timezone. `core_users` has only id, email, name, role, state and language (`accounts.rs:9-19`). This needs new columns, an admin/self edit UI and an API.
  - **Presence and status:** none exists (see the cross-cutting note).
  - **Guests and the member/guest count:** no guest role.
  - **"Projects".** There is no org-level project entity. Tasks projects (`tasks_projects`) are the nearest, but they are separate from drive folders and calendars.
  - **Search "by role or project":** the directory searches name or address only.
- (d) Owner decisions:
  - Where personal **contacts** go; the board has no contacts section, and contacts CardDAV sync exists.
  - Whether People moves to ortus-core.
  - Presence model and privacy (local time, "on site").
  - A unified "project" entity across tasks, drive, calendar and chat.

**E2E to move:**
- `ortus-calendar/web/e2e/people.spec.ts:20`
- `people.spec.ts:36` (contacts)
- `phone.spec.ts:89`
- `a11y.spec.ts:13`
- `app.spec.ts:22`

**Size: L** (profile fields, presence, guests and the project entity are all new server data).

---

### Approvals (Approvals.dc.html)

**What it shows**
- H1 with a "New request" button.
- Tabs: "Waiting for me · 3" / "Sent by me" / "Decided".
- A list of requests: Invoice (amount, due time), Leave (dates, working days), Software (yearly cost).
- Detail article:
  - Title and "Waiting for you · due today 14:00".
  - A `dl` with Amount, Cost code and Supplier.
  - An attached PDF ("opens in Drive").
  - Steps: submitted with a quote, "approves – waiting for you", and a non-person step "Accounts pays".
  - A Comment textarea and Approve / Decline / Ask a question buttons.

**Current screen:** `ortus-tasks/web/src/approvals.ts`, element `ortus-approvals-home` (`:15`). It is a plain list of `GET /docs/reviews/mine` (`:64`), meaning **document approval and signing routes only**. Clicking one opens `/approvals?review=` and the docs app's `ortus-docs-review` (`approvals-app.ts`; `ortus-docs/web/src/review.ts`). That screen shows the document, Approve/Sign and Send back (`review.ts:505-506`, `decide` `:443`, `POST /docs/reviews/:id/decide`), and the route steps (`:521`).
The start card is `approvals-today.ts`.
The server side lives in ortus-docs (`src/review.rs`, `decide` `:535`). `ortus-tasks/src/approvals.rs` holds only the signing keys and CA.

**Verdict: ADDS a new screen** (generic request inbox). It replaces the current list. The docs review stays for document routes.

**Gaps**
- (a) Layout and visuals: list + detail split, tabs, a structured facts `dl`, an attachment card and a step timeline.
- (b) UI features:
  - "New request" with a form per type.
  - The Sent by me and Decided tabs.
  - Decline (today "send back" requires a comment).
  - "Ask a question".
  - The detail inline instead of navigating to the docs review.
- (c) Data and server (none of this exists):
  - **Generic request types** (invoice, leave, purchase) with typed fields: amount, cost code, supplier, dates.
  - **An attachment link to Drive.**
  - **Non-person steps** ("Accounts pays").
  - **List endpoints for "sent by me" and "decided".** Only `/docs/reviews/mine` exists.
  - **A "question" action**, a back-and-forth thread on a request.
  - **Leave tie-in** to a leave calendar (see CalendarWeek).
  - "invoice" or "leave" appear in no server crate except `ortus-core/src/hosted_billing.rs`, which is unrelated SaaS billing.
- (d) Owner decisions, the largest on this set of boards:
  - Turn approvals into a generic workflow or forms engine (request types, who defines them, finance and HR integration), or keep it document-only and restyle.
  - Where it lives (ortus-tasks vs ortus-docs).
  - How signing (qualified e-signature, `sign.spec`) fits the new detail pane.

**E2E to move:**
- `ortus-docs/web/e2e/editor.spec.ts:81` (sent for approval, reviewed, approved)
- `ortus-docs/web/e2e/sign.spec.ts:6`
- `ortus-tasks/web/e2e/today.spec.ts:45` (the approvals card)
- `ortus-tasks/web/e2e/a11y.spec.ts:13` (`/approvals` in PAGES, `:9`)
- `ortus-core/web/e2e/shell.spec.ts:25` (app path)

**Size: L.** A restyle limited to document routes, with tabs added, would be M; it still needs "sent" and "decided" endpoints in ortus-docs.

---

### Tasks (Tasks.dc.html: tasks board)

**What it shows**
- H1 with the project name, "Tasks · 23 open", and "New task".
- Filters: Assignee / Label / Due (Any time, This week, Overdue).
- Four columns with counts: To do · 9, In progress · 6, **Review** · 3, Done · 41.
- Cards show the title, **label chips** (Client, Drawings, Structure), an assignee avatar, a due date (with "Overdue" in red) and a **comment count / "Jonas commented"**. "Done" cards show "Done Tue · Daniel".
- A dashed "Drop here" placeholder and a card in the "Being moved" state.
- A hint: "Space to pick up, arrows to move, Space to drop".

**Current screen:** `ortus-tasks/web/src/board.ts`.
- Views: board, list, timeline, mine (`:9`).
- Columns are `todo/doing/waiting/done` (`:35-40`; server `STATES` in `ortus-tasks/src/store.rs:51`).
- Cards show title, assignee, due and checklist count (`card` `:626`).
- Mouse drag-and-drop (`:631-642`, `:681-690`). Keyboard moves are the state select (`:763`) and Move up/down buttons (`order` `:655-668`), both inside the task dialog.
- Project picker in the crumbs (`:815-817`). Task dialog with checklist.

APIs: `GET /tasks/projects`, `/tasks/projects/:id`, `/tasks/mine`, `POST /tasks/tasks`, `PATCH /tasks/tasks/:id {state, before}`, plus the checks routes.

**Verdict: RESTYLES** the board view, with new card data.

**Gaps**
- (a) Layout and visuals: column counts are already in the H2s; label chips; a red overdue chip; a drop placeholder; the being-moved style; a header with the open count.
- (b) UI features:
  - **Filter bar.** Assignee and due can be filtered client side.
  - **Keyboard pick-up / arrow / drop on the board itself.** Today keyboard users can only change a column or order through the dialog.
  - **"Done by X on day"**: `done_at` exists, but "by" is not stored.
  - A limit or collapse for the Done column.
- (c) Data and server:
  - **Labels:** no label column or table (0 matches for "label" in `ortus-tasks/src/store.rs` and `api.rs`; schema `store.rs:24-38`).
  - **Comments on tasks:** none exist, so no comment count or "X commented".
  - **Who completed a task:** `done_at` only.
  - **"Review" column:** `STATES` is fixed at `waiting` (`store.rs:51`). It could be a relabel, or configurable columns.
- (d) Owner decisions:
  - "Review" vs "Waiting" (rename only, or per-project columns).
  - Labels per project or org-wide.
  - Task comments (or linking to a chat thread).
  - The board drops the **list, timeline and mine views and the checklist count**. Keep them?

**E2E to move:**
- `ortus-tasks/web/e2e/board.spec.ts:9` (a project board)
- `board.spec.ts:85` (phone)
- `today.spec.ts:28`
- `a11y.spec.ts:13`
- `app.spec.ts:13`

**Size: L** (labels and comments are new server data). The restyle with filters and keyboard DnD alone is M.

---

## Summary table

| Board | Current screen | Verdict | Size |
|---|---|---|---|
| Calendar (day) | ortus-calendar `calendar.ts` day view | Replaces day renderer | L (M UI-only) |
| CalendarWeek | same, week view | Restyle | S (L with shared calendars) |
| EventNew | `calendar.ts` editor dialog | Restyle + extend | M (L with reminders, call link, kinds) |
| Drive | ortus-drive `drive.ts` | Restyle | M |
| ShareDialog | ortus-drive `viewer.ts` share dialog | Restyle | M (L with notify, activity, guest edit) |
| DocEditor | ortus-docs `editor.ts` | Restyle | S–M, no server |
| People | ortus-calendar `people.ts` | Replace/add profile | L |
| Approvals | ortus-tasks `approvals.ts` + docs `review.ts` | New screen | L |
| Tasks | ortus-tasks `board.ts` | Restyle + new data | L (M UI-only) |
