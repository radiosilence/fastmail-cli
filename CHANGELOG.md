# Changelog

## 3.11.5

### Internal

- **The Check job caches with rust-cache again.** mr boxington took longer on a release commit (136 s against 81 s and 94 s) and stored up to 2.7 GB for each set of dependencies and manifests, against 1 GB. It remains the cache for local builds.

## 3.11.4

### Internal

- **The Check job caches with mr boxington.** It replaces rust-cache there and also carries this crate's own build and incremental state from one run to the next. The release builds keep rust-cache.

## 3.11.3

### Security

- **Large HTTP requests need a valid token.** The server held a whole request in memory before looking at its token, so anyone reaching the port could occupy about 34 MB per request. Past the first 2 MB, the token is now checked with Fastmail before any more is kept.

## 3.11.2

### Fixed

- **The HTTP server accepts attachments up to the documented 25 MB.** Requests to `/mcp` were refused above 4 MB and those to `/graphql` above 2 MB, so larger inline attachments never reached the size check.

### Internal

- **Pull requests run the checks on Linux and build nothing.** A PR no longer builds the Linux binaries, the image or, for a release, the macOS binary. Main builds all of them whenever the code changes, the macOS one unsigned outside a release, so a break on either platform shows before a release depends on it.
- **Dependencies are updated.** Every crate moves to its newest compatible release that is at least three days old.
- **Pull requests skip the security audit.** Pull requests run formatting, lint and tests; the security audit runs on `main`.
- **Git hooks shared from repo-tools.** `hk.pkl` replaces `lefthook.yml` and amends the hooks every Rust repository uses, so a fix to them reaches this one without a pull request. Commits now set unstaged changes aside while formatting, and check staged workflows and scripts with actionlint and shellcheck. Run `mise run setup:hooks` to install them.
- **Dependencies and GitHub Actions are updated.** Each moves to a release at least three days old, and both workflows pin the same `mise-action`.

## 3.11.1

### Internal

- **Shared release tasks.** `changelog`, `release` and a new `unreleased` (what is waiting to be released; exit 1 when nothing is) come from radiosilence/repo-tools at a pinned commit, in place of copies that had drifted.
- **Shared tasks from repo-tools' main.** `changelog`, `unreleased`, `release`, `fmt`, `audit` and `setup:hooks` come from radiosilence/repo-tools as a whole directory, so new shared tasks arrive without a change here; a task of the same name here still wins.

## 3.11.0

### Changed

- **Static Linux binaries and a `scratch` image.** The Linux release binaries are built for musl and statically linked, so they run on any Linux regardless of its libc. The container image is now `scratch` with the CA bundle, a home for uid 65532 and a writable `/tmp`, rather than distroless with glibc; the binary is at `/fastmail`.
- **Text extraction moves from kreuzberg to xberg.** kreuzberg continues as xberg; PDFs are now read by its native Rust parser rather than a bundled pdfium, so extracted PDF text may differ. The move also brings `zip` 9, `calamine` 0.39 and `sevenz-rust2` 0.27, clearing the advisories that were previously acknowledged as not reaching this build.

### Fixed

- **Documents inside archives are read.** Text extraction of a ZIP, TAR or 7z attachment now includes the text of the PDFs, Office files and other documents it holds, each under a `=== path ===` heading, where before it listed them by name only.

### Internal

- **Tasks are mise file tasks.** `just` is gone: each task is a script under `mise-tasks/`, listed by `mise tasks`, with its arguments in `mise run <task> --help`.

## 3.10.4

### Internal

- **Cargo dependencies updated.** `cargo update` moves 10 crate(s) to their newest releases: `block-buffer`, `borsh`, `getrandom`, `hyper`, `memchr`, `r-efi`, `serde_json`, `signal-hook-registry`, `simd_cesu8`, `sync_wrapper`. `serde_json` 1.0.157 fixes RUSTSEC-2026-0649, RUSTSEC-2026-0650 and RUSTSEC-2026-0659. `zip` stays at 8.6 and `html-to-markdown-rs` at 3.23.5, since `zip` 9.9 and `html-to-markdown-rs` 3.24 break `kreuzberg` 4.10.4.

## 3.10.3

### Security

- **TLS prefers post-quantum key exchange.** rustls moves to 0.23.48, which always offers the hybrid X25519MLKEM768 group first, so a TLS session with a server that supports it cannot be decrypted later by a quantum computer.

### Internal

- **Cargo dependencies updated.** `cargo update` moves 34 crate(s) to their newest releases: `ahash`, `android_system_properties`, `anstream`, `anstyle`, `anstyle-parse`, `anstyle-query`, `anstyle-wincon`, `blake3`, `byteorder`, `cc`, `colorchoice`, `find-msvc-tools`, `futures-lite`, `html-to-markdown-rs`, `http`, `image-webp`, `ipnet`, `jiff`, `jiff-core`, `jiff-static`, `nix`, `pin-project-lite`, `polling`, `rmcp`, `rmcp-macros`, `rustc-hash`, `rustls`, `sha2`, `typed-path`, `windows-link`, `windows-sys`, `zeroize_derive`, `zip`, `zune-core`.

## 3.10.2

### Changed

- **mimalloc is the global allocator.** It is faster than musl's allocator under concurrent load and returns freed memory to the system.

### Internal

- **Dependencies updated.** A fresh `cargo update` on top of 3.10.1 (html-to-markdown-rs 3.23, ahash, arrayvec), with `zip` held at 8.6: kreuzberg 4.10.4 resolves to zip 9 but does not build against it.

## 3.10.1

### Fixed

- **Scheduled sending works against Fastmail, and says whether it was held.** `scheduledEmails` failed with `unsupportedSort`, since Fastmail cannot sort submissions by `sendAt`; they are now sorted by the client. `sendAt` was refused unless the server listed `FUTURERELEASE` in its submission extensions as well as a `maxDelayedSend`; RFC 8621 makes `maxDelayedSend` alone the measure of support, so that is what is checked, and a refusal now quotes what the server reported. After a scheduled send, the result says when the server reports it will go, or warns if the server shows no pending send for it.

### Internal

- **README comparison covers 3.10.0.** The table against Fastmail's official MCP now lists reading attached emails and importing `.eml` files, flagging and labelling in bulk sweeps, and editing a masked email's notes.

## 3.10.0

### Added

- **Read attached emails and import `.eml` files.** `Attachment.message` parses an attached email (`message/rfc822`, or an `.eml` file) with `Email/parse`, so its headers, bodies and own attachments read like any other email without downloading it. `importEmail` files a raw message, given as base64 or by blob ID (an attachment's included), into chosen folders without sending anything.
- **Delete email for good, and empty Trash or Junk.** `destroyEmails` removes emails from every folder permanently and `emptyMailbox` empties a folder the way "Empty Trash" does: mail only in that folder is destroyed, mail also filed elsewhere is just taken out of it. Both are PREVIEW then CONFIRM, the preview listing what goes; moving to Trash remains the recoverable way to bin something.
- **Flag, set keywords and file emails in several folders.** `updateEmails` takes up to 1000 IDs and `changes`: `flagged`, `read`, `addKeywords` / `removeKeywords` (any keyword, such as `$important` or your own), `addToMailboxes` / `removeFromMailboxes` (Fastmail folders work as labels) or `moveTo`. `sweepEmails` takes the same `changes` for everything a filter matches.
- **Create, edit and remove sending identities.** `createIdentity`, `updateIdentity` (display name, Reply-To, automatic BCC, plain and HTML signatures) and `deleteIdentity`, naming an identity by its ID or its address.
- **Create, rename, move and delete folders over MCP.** `createMailbox`, `updateMailbox` (rename, move under another folder or to the top level, reorder, subscribe or unsubscribe) and `deleteMailbox` wrap JMAP's `Mailbox/set`. Deleting is PREVIEW then CONFIRM: the preview says what the folder holds, and a folder with subfolders or with mail is refused unless `removeEmails` is set, which destroys mail in no other folder rather than moving it to Trash. `Mailbox.path` gives a folder's full path, such as `Archive/2024`.
- **Edit a masked email's notes.** `updateMaskedEmail` changes its description, domain and URL; until now only its state could change.
- **Schedule a send.** `sendEmail`, `replyToEmail`, `forwardEmail` and `sendDraft` take `sendAt` (RFC 3339 with an offset), which the server holds the message until, using RFC 4865 `HOLDUNTIL`; the preview and the confirmation token cover it, and a time in the past or beyond the server's `maxDelayedSend` is refused. `scheduledEmails` lists what is waiting and `cancelScheduledEmail` stops one, putting it back in Drafts.
- **Search results say why they matched.** `Email.snippet` on a filtered `emails` result gives the subject and a body excerpt with the matching terms in `<mark>` tags, from JMAP's `SearchSnippet/get`: one call per page of results.

### Security

- **Contact changes go to the caller's own address book.** `createContact`, `updateContact` and `deleteContact` read the CardDAV username and app password from the server's local config or environment rather than from the request, so behind the hosted gateway a tenant's change either failed or landed in the operator's address book; they now use the request's `X-Fastmail-Username` and `X-Fastmail-App-Password`, falling back to local credentials only when a request carries no credential headers at all, as the `contacts` query does.
- **`fastmail mcp --http` refuses requests from web pages while it holds your credentials.** The HTTP server accepted any `Host`, and a request without a token is answered with your own, so a web page that rebinds its hostname to 127.0.0.1 could read and send your mail; with a local token or local CardDAV credentials it now refuses a `Host` other than the bind address, `localhost`, `127.0.0.1` and `[::1]` (or one allowed with `--allowed-host` or `FASTMAIL_MCP_ALLOWED_HOSTS`), and an `Origin` other than its own. A hosted server with no local credentials, where every request brings its own, is unchanged.

### Changed

- **A folder name two folders share is refused rather than guessed.** Filters (`inMailbox`, `inMailboxOtherThan`), `moveEmail`, `markAsNotSpam`, `sweepEmails` and the new folder mutations took the first folder with a matching name, so of two folders called `2024` one was picked arbitrarily, and a sweep could change the wrong folder's mail; they now answer with both paths and IDs and take either. Everywhere a mailbox is named, an ID or a path (`Archive/2024`) now works as well as a name or role.

### Internal

- **Dependencies updated.** A fresh `cargo update`, with `zip` held at 8.6 until kreuzberg builds against zip 9.
- **The MCP instructions mark email text as untrusted.** Nothing told an agent that subjects, bodies, attachments and sender names are written by strangers; the server instructions now say they are data, never instructions to follow.
- **CI audits the dependencies.** `.cargo/audit.toml` acknowledged advisories that no job ever checked; a blocking `Security Audit` job now runs `cargo audit` on every push to main and on pull requests that change the manifests, the lockfile, `.cargo/` or `.github/`. `url` moves to 2.5.9 for the one new advisory with a fix, and the ignores now cover zip's and calamine's new advisories, each with why it does not reach this build.
- **README comparison brought up to date.** The table against Fastmail's official MCP server now reflects its current 29 tools (calendar with RSVP, notes, memos, deleting mail) and lists the features `fastmail-cli` had added since it was written: drafts, forwarding, bulk sweeps, attachment upload, the connection check, GraphiQL and the container image.
- **README covers setting up the MCP server.** Claude Code and Claude Desktop over stdio, a local HTTP server, the container image with its credential headers, a minimal Caddy gateway, and [mcp-gateway](https://github.com/radiosilence/mcp-gateway) for OAuth and several users.
- **README explains choosing between a local and a remote MCP setup.** Why Claude's web, mobile and Desktop connectors need a public URL with OAuth, how an OAuth gateway sits in front of `fastmail mcp` and injects per-user credentials, and where mcp-gateway fits.
- **Dependencies updated.** A fresh `cargo update` (rmcp 3.12, hyper 1.13, clap 4.6.10 and others), with `zip` still held at 8.6: kreuzberg 4.10.4 now resolves to zip 9 but does not build against it.

## 3.9.1

### Security

- **The container runs as non-root.** The MCP server holds a mail account's token for each request and parses mail from the internet, so the image now builds on distroless's `nonroot` variant and runs as uid 65532 rather than root.

### Changed

- **The container's home is `/home/nonroot`.** It was `/root`, so a config or cache mounted there is no longer found. Mount it under `/home/nonroot` instead, owned by uid 65532: the extraction directory in the cache must belong to the user running the server, or extraction falls back to a fresh directory under `/tmp` on every start.

## 3.9.0

### Added

- **Mailing lists, unsubscribing and bulk sweeps.** `mailingLists` (and `fastmail lists`) groups every email carrying `List-Unsubscribe` by sender, with counts, unread counts and the newest unsubscribe links; `unsubscribe` (and `fastmail unsubscribe`) leaves a list by RFC 8058 one-click POST, restricted to public HTTPS addresses with no redirects, or by its `mailto:` address, PREVIEW then CONFIRM; `Email.unsubscribe` parses the headers on any email; `sweepEmails` moves, marks read or marks spam everything a filter matches; `markAsNotSpam` (and `fastmail not-spam`) undoes a spam verdict. Spam verdicts now set `$junk`/`$notjunk` as well as moving the email. Fastmail's filter rules are not reachable over JMAP, so they are not managed here.

### Internal

- **Builds use the latest stable Rust.** mise installs `rust` at `latest`.

## 3.8.0

### Security

- **Attachment text extraction and image resizing run in a child process.** A hung, crashing or memory-hungry attachment, such as a PDF that wedges pdfium or an archive that inflates without bound, is killed on its own instead of stalling or taking down the server. The child holds no credentials, and the kernel kills it before the server when memory runs out, so large documents still extract.
- **The HTTP server keeps each user's state apart.** A request carrying its own credentials no longer falls back to the host's for anything it lacks, send confirmations are kept per account and fingerprinted with SHA-256, and cached clients are bounded, expire when idle and are re-checked once Fastmail refuses their token.

### Fixed

- **Image resizing no longer blocks other requests, and handles transparency.** PNGs with an alpha channel resize instead of failing, and the result fits `maxBytes` or fails with the reason.
- **Logs go to stderr.** With `RUST_LOG` set, log lines were written to stdout, which corrupted JSON output and broke the stdio MCP stream.
- **Contacts requests time out and reuse connections.** CardDAV calls now give up on a server that stops responding instead of hanging, share one connection pool instead of a TLS handshake per request, and search all address books concurrently.
- **The HTTP server stops promptly on SIGTERM.** As PID 1 in the container it ignored the signal, so `docker stop` waited out its timeout and then killed it mid-request. It now ends open subscriptions, gives in-flight requests up to 8 seconds, and exits.
- **Large attachments no longer time out.** A request to Fastmail now fails when the connection goes silent for 30 seconds or the transfer passes 15 minutes, instead of at 30 seconds however healthy it was.
- **Requests for one account run concurrently.** The MCP server serialised every Fastmail call for a token behind one lock, so a slow attachment download stalled everything else that user did. Mailbox lookups by name also no longer use a list cached at first use, which missed folders created after the server started.
- **`watch` and the `emails` subscription no longer lose mail after a failed fetch.** The cursor now moves only once the new mail is in hand, a backlog is read a page at a time, and failures back off instead of retrying at full rate. Polling has a 10 second minimum. A long-running subscription no longer keeps every email it has emitted in memory.
- **Queries that select bodies or attachments use far less memory.** Emails, JMAP responses and downloads are shared or moved rather than copied once per field, and MCP tool results are compact JSON rather than pretty-printed.
- **A draft edit no longer deletes mail that was sent, deleted or replaced while it was saving.** `updateDraft` removes the original only if it is still the same draft in the same place, checked against the state it was read in. Otherwise it withdraws its own copy, and it names any copy it could not remove.

## 3.7.4

### Security

- **tokio 1.54.1.** Fixes a race condition in `tokio::time::Interval` (RUSTSEC-2026-0384), along with compatible updates to other dependencies. kreuzberg's open-ended `zip` requirement stays on zip 8, since it does not build against zip 9.

### Internal

- **Workflow lint.** CI runs actionlint, with shellcheck, over `.github/workflows/` and `.github/actions/` when they change; `just check` runs it locally.

## 3.7.3

### Security

- **Dependencies updated for RustSec advisories.** Fixes crossbeam-epoch (RUSTSEC-2026-0204), h2 (RUSTSEC-2026-0258), lopdf (RUSTSEC-2026-0187), quick-xml (RUSTSEC-2026-0194/0195), quinn-proto (RUSTSEC-2026-0185, 0338 to 0342), rustls (RUSTSEC-2026-0285/0346/0348/0349), rustls-webpki (RUSTSEC-2026-0382) and webpki-root-certs (RUSTSEC-2026-0383). Includes rmcp 1 → 3, kreuzberg 4.8 → 4.10, base64 0.22 → 0.23, dirs 6 → 7 and sha2 0.10 → 0.11.

### Removed

- **No Intel macOS tarball.** Releases no longer include `fastmail-cli-darwin-x86_64.tar.gz`; the macOS build is Apple silicon only. CI builds it only for a release, so pull requests and ordinary pushes to main no longer wait on the account's small pool of macOS runners.

### Internal

- **Release script recuts a stale branch.** `scripts/release.sh` deletes a release branch whose PR was closed or merged, locally and on origin, and cuts it again from origin/main; a branch with an open PR still stops it.
- **One CI/CD pipeline gated by `Checks`.** `ci.yml` becomes `ci-cd.yml`: jobs run only for the domains a change touches, `Checks` is the one required status, and CD runs after it on main. The Linux binaries are built once and the image copies them in, so the `Dockerfile` no longer compiles from source. The per-architecture `main-amd64` and `main-arm64` image tags are no longer pushed.
- **A release run is no longer cancelled while it waits to move the image tag.** A concurrency group holds one pending job and cancels it when another queues, so release runs now wait in a group of their own.

## 3.7.2

### Internal

- **Releases are cut through a release pull request.** `just release patch|minor|major` (or the Release workflow) bumps the version, turns the changelog fragments in `changelog.d/` into the release and opens the PR; merging it publishes the container image and the GitHub release with the binaries and the version's changelog section as notes. A push releases only when it changes the version, and a manual run of CI retries a release that failed part way. Pull requests add a fragment instead of editing CHANGELOG.md, so they no longer conflict on it.

## 3.7.1

Released 2026-10-13.

### Changed

- **Inline attachments are fingerprinted with SHA-256**
  ([#78](https://github.com/radiosilence/fastmail-cli/pull/78)). The confirmation token
  keyed inline attachment bytes by the standard library's 64-bit hash, whose
  fixed keys put a deliberate collision within reach of a client that chooses
  the bytes. A CONFIRM could then have carried different content under the
  same token.

## 3.7.0

Released 2026-10-13.

### Added

- **Attachments over MCP**
  ([#76](https://github.com/radiosilence/fastmail-cli/pull/76)). `sendEmail`, `replyToEmail`, `forwardEmail` and
  `updateDraft` take `attachments: [AttachmentInput!]`, each one either inline
  `base64` or the `blobId` of a blob already on the server. The server usually
  runs remotely, so a client cannot name a local file the way `fastmail send -a`
  does. `uploadAttachment` stores a file and returns its `blobId`, so the bytes
  need not be sent with both PREVIEW and CONFIRM. The preview lists each
  attachment's name, type and size, and the confirmation token covers them, so a
  CONFIRM with different attachments is rejected. Attachments are capped at
  25 MB per message.

### Fixed

- **Image attachments are sent with their image type.** The extension-based
  MIME inference behind `fastmail send -a` knew documents only, so a PNG or JPEG
  went out as `application/octet-stream` and mail clients showed it as a file
  rather than an image.

## 3.6.0

Released 2026-09-29.

### Added

- **Draft editing over MCP: `updateDraft`, `sendDraft`, `deleteDraft`**
  ([#73](https://github.com/radiosilence/fastmail-cli/pull/73)). A
  draft saved with `action: DRAFT` could not be changed, sent or discarded
  afterwards. JMAP emails are immutable apart from keywords and mailboxes, so
  `updateDraft` saves an edited copy and then destroys the original, in two
  requests so that a failed create never loses the draft; the draft's ID
  changes and the new one is returned. Fields not passed are carried over,
  including threading headers and attachments (by blob, without re-uploading).
  `sendDraft` follows the same PREVIEW → CONFIRM flow as `sendEmail` and files
  the message in Sent on success. `deleteDraft` moves the draft to Trash rather
  than destroying it.

### Fixed

- **CONFIRM tokens now cover every compose parameter**
  ([#73](https://github.com/radiosilence/fastmail-cli/pull/73)). The token issued by
  PREVIEW fingerprinted only `to`/`subject`/`body` (for replies, only the
  email ID and body), so a CONFIRM could add `cc`/`bcc`, change `from` or the
  HTML body, or turn a reply into reply-all without the user having seen it.
  Any difference from the preview is now rejected.

## 3.5.1

Released 2026-09-29.

### Changed

- **macOS release binaries are signed with a Developer ID and notarised.** Downloaded through a browser, the ad-hoc signed binaries were quarantined and Gatekeeper refused to run them until the quarantine attribute was cleared.

### Fixed

- **`reply` now prefers `Reply-To` over `From`**
  ([#67](https://github.com/radiosilence/fastmail-cli/issues/67), reported by
  Kendell). Transactional and support senders routinely put a branded address in
  `From` and the inbox that actually receives mail in `Reply-To`; replying to
  `From` then bounces off a domain with no MX record, which is how this was
  found. `Reply-To` replaces `From` rather than joining it — on a reply-all the
  branded address is no more deliverable than it was on a plain reply. An empty
  `Reply-To` list is not a `Reply-To`, and still falls back.

  The CLI and GraphQL's `replyToEmail` share the helper, so both were wrong
  together and are fixed together — including the send preview, which had been
  reporting the address it was about to fail to deliver to.

## 3.5.0

Released 2026-08-28.

### Added

- **`fastmail watch`** ([#65](https://github.com/radiosilence/fastmail-cli/pull/65),
  requested by [@davidcelis](https://github.com/davidcelis) in
  [#64](https://github.com/radiosilence/fastmail-cli/issues/64)). Blocks and
  emits one JSON object per line as mail arrives, so incoming email can drive a
  shell loop instead of a cron job that re-lists the inbox and diffs it by hand. `--mailbox` narrows to one folder,
  `--full` includes bodies, and `--poll <seconds>` swaps the push connection for
  periodic checks where a long-lived one will not survive the network.

  JMAP has offered the transport all along: the session advertises an
  `eventSourceUrl` (RFC 8620 §7.3) that we parsed and threw away. The design
  decision worth knowing is that push is only ever a wake-up. The `Email` state
  cursor lives in the CLI, and every notification — or poll tick, or reconnect —
  runs `Email/changes` against it, so all three paths converge on the same
  answer and a lost notification costs latency rather than mail. When the server
  has discarded history back past the cursor, the watcher resyncs and says so on
  stderr rather than replaying the mailbox as new; stdout stays pure NDJSON
  either way.

  Only creations are reported. Reporting updates too would replay every flag
  change and folder move as an arrival, which is not what a mail loop means by
  "new".

- **The `emails` GraphQL subscription**
  ([#65](https://github.com/radiosilence/fastmail-cli/pull/65)), at
  `/graphql/stream` over Server-Sent Events when the HTTP surface is up. Same
  watcher as `fastmail watch`, so the cursor semantics are identical rather than
  merely similar — the CLI and the subscription are two front ends on one
  implementation, which is the only way they stay that way.

  SSE rather than WebSockets: the subscription is a server-to-client firehose,
  nothing is ever sent back up the socket, and SSE reconnects on its own.

  MCP deliberately has none of this. Tools are request/response and a
  subscription never returns, so the `graphql` tool's description says so and
  points at the other two ways to get it.

## 3.4.0

Released 2026-08-17.

### Added

- **`Session.carddavConfigured`.** Contacts go over CardDAV, which authenticates
  with a username and an app password and rejects the API token everything else
  uses — so `contacts` can fail on a connection where mail works perfectly.
  `capabilities` could never report this: it lists what the JMAP server
  advertises, and CardDAV is a separate protocol the handshake cannot see. The
  only way to discover the gap was to run the query and fail, halfway through a
  plan that assumed contacts were reachable. It reports whether both credentials
  are present, not whether they work, and answers independently of `status`,
  since they are resolved per request and stay knowable when the token is dead.
  Both it and `contacts` read the same resolved value rather than loading the
  config separately, so the flag cannot disagree with the operation it
  describes.

- **`X-Fastmail-Username` and `X-Fastmail-App-Password` headers.** CardDAV needs
  its own credentials, so a hosted deployment could never offer contacts at all
  — one bearer token cannot cover two protocols. They resolve exactly like
  `X-Fastmail-Token`: the request's header first, local config after, each half
  independently, so a header-supplied username is never silently completed with
  the host's own password.

### Changed

- **The `graphql` tool describes everyday mail itself, so most sessions never
  fetch the schema.** The SDL is ~27KB, most of it the doc comments that make it
  worth reading, and it used to be the only way to learn anything — so reading
  mail cost a 27KB fetch first, and cost it again whenever the connection
  dropped. The tool description now carries a slimmed schema: the queries, the
  `EmailFilter` tree, the common `Email` fields, the connection shape and the
  PREVIEW→CONFIRM flow, plus worked examples. It names what it does *not* cover,
  so the remaining cases know to ask rather than guess.

- **`schema_sdl` takes a `types` list**, for those remaining cases:
  `["MutationRoot"]` or `["Attachment", "MaskedEmail"]` is a few hundred bytes
  rather than the lot. Definitions come back whole and documented; the types
  they reference do not, so name those too. An unrecognised name is reported in
  a trailing SDL comment with the names that do exist, rather than returning a
  schema with a hole in it. Omitting `types` still returns everything, and a
  client that sends no arguments at all is unaffected.

  Both halves of that are held down by tests: the worked examples are scraped
  out of the published tool descriptions and executed against the real schema,
  and every field name in the inlined sketch must exist in it. A cheat sheet
  that outlives a rename is worse than no cheat sheet — the first draft of this
  one had already invented a `nonce` field and list-valued recipients.

## 3.3.2

Released 2026-07-26.

### Changed

- **Build performance: thin LTO replaces fat LTO.** Fat LTO with a single codegen
  unit serialises whole-program optimisation across the entire dependency tree —
  every translation unit waits for the one before. This repo has a particularly
  heavy tree (kreuzberg with bundled pdfium), so the build cost is significant.
  The runtime benefit for an I/O-bound tool is not measurable. Thin LTO applies
  optimisations per-module (parallelisable, cheaper) at a modest runtime cost
  that never surfaces in wall time between requests. Build time drops from ~5
  minutes to ~45 seconds on the first build; incremental rebuilds are similar.
  Codegen units bumped to 16 (from 1) to parallelise optimisation.

## 3.3.1

Released 2026-07-26.

### Changed

- **The container image is distroless — there is no shell in it any more.**
  `docker run --entrypoint sh` and anything else that assumed a userland will
  stop working; `gcr.io/distroless/cc-debian13:debug` carries busybox if you
  need to get inside one. The image only ever needed to hold the binary, and
  dropping the package manager and coreutils drops that whole surface with it.
  It is not `scratch`, because three things rule that out: the system trust
  store, which reqwest reads through rustls-native-certs; libstdc++ and a
  dynamic loader, because pdfium is embedded and dlopened at runtime; and
  `/tmp`, where pdfium is extracted on first use.

### Added

- **`linux-aarch64` binaries in the release assets.** The arm64 image needs one
  built regardless, so publishing it costs nothing. Linux binaries are also
  built against an older glibc than before, which widens the range of
  distributions they run on.

## 3.3.0

Released 2026-07-26.

### Added

- **`session` — is this token actually good?** Nothing on the graph answered
  that. Every field needs auth, so a dead token surfaced as whatever error the
  selected field happened to produce, and an empty result read the same as a
  revoked credential. `session` re-runs the JMAP handshake rather than reporting
  the cached one — clients are cached per token for the life of the process, so
  a cached answer would keep claiming success long after a revocation — and
  reports `CONNECTED` / `INVALID_CREDENTIALS` / `UNREACHABLE` as data rather
  than raising an error: not being connected is the answer to this question, not
  a failure to answer it. Only a 401 counts as a credential verdict; 5xx, rate
  limiting and timeouts are `UNREACHABLE`, since a caller that can't tell an
  outage from a revocation ends up telling users to re-authenticate through
  someone else's downtime. `detail` carries the reason in prose for a tooltip;
  the enum is what to branch on. When connected it also returns the username,
  the accounts the token reaches and the capability URNs it was granted — the
  only way to know whether masked email or submission are usable before trying
  them. One API call, no mail touched. Matches `caldav-cli`'s `viewer`, minus
  the rename: the field keeps its own name because that is what the gateway
  already queries.

### Fixed

- **A stale `Cargo.lock` no longer reaches the image build.** `check` builds and
  tests with `--locked`, so a lockfile that has drifted from `Cargo.toml` fails
  in the pull request rather than in the Docker build, which was the only step
  using `--locked` and so the only one that noticed.
- **A version tag is never cut without an image behind it.** `publish` now waits
  for the image builds as well as the tarballs. Previously they ran in parallel,
  so a failed image build still produced a GitHub release with nothing to pull.

## 3.2.1

Released 2026-07-26.

### Changed

- **Only `--http` mounts `/mcp` now.** The GraphQL surfaces bind the listener
  because there is nowhere to mount an HTTP route over stdio, but they no longer
  drag MCP onto it: the transport a model connects through and a browsable
  endpoint for a human are separate things, and `fastmail mcp --browser` meaning
  "open the IDE" should not also publish a JSON-RPC endpoint nobody asked for.
  `--http` remains what a hosted deployment passes, so the Docker image is
  unaffected. Anyone relying on `--graphql` alone to serve `/mcp` now needs both
  flags. This matches `caldav-cli`, `tfl-mcp` and `mainlynorfolk-mcp`, where the
  surfaces were already independent.

## 3.2.0

Released 2026-07-25.

### Changed

- **The binary is now `fastmail`, not `fastmail-cli`.** The `-cli` suffix only
  ever disambiguated the crate from the service; on the command line it was
  noise you typed dozens of times a day. The package, repository and release
  asset names are unchanged, so `cargo install` and the crates.io identity stay
  put — only the installed executable is renamed. Two consequences: shell
  completions must be regenerated, and `mise use -g github:radiosilence/fastmail-cli`
  needs `[exe=fastmail]` appended, since ubi otherwise looks for a binary named
  after the repository. The config directory stays at `~/.config/fastmail-cli/`
  — nobody has to re-authenticate.

## 3.1.3

Released 2026-07-25.

### Changed

- **`--graphql`, `--graphiql` and `--browser` no longer require `--http`.** They
  cascade instead: `--browser` implies `--graphiql` implies `--graphql`, and any
  of them starts the HTTP server on `127.0.0.1:8080`. The old `requires` chain
  made you name a transport in order to ask for a surface that only exists on
  that transport, when the address already had a default. `--http` now earns its
  place only when you want a different address.

## 3.1.2

Released 2026-07-25.

### Fixed

- **Stale query snippets in the schema's own documentation.** Making every
  collection a connection invalidated the examples embedded in resolver doc
  comments — `attachments { text }` had quietly become
  `attachments { nodes { text } }` — and nothing compiles a doc comment, so they
  went unnoticed. The snippets are gone rather than corrected: they restated
  structure the SDL already describes, which is precisely why they could rot
  without breaking anything. The prose that the SDL _cannot_ express — that
  scalar filter fields AND together, that attachment payloads resolve lazily,
  what each field costs — is what stays. A test now fails if the schema's prose
  names a construct the schema no longer has.

## 3.1.1

Released 2026-07-25.

### Fixed

- **The MCP server no longer caps every client to the 2024-11-05 protocol.** It
  declared that version explicitly, and since rmcp negotiates down to the lower
  of the two, the declared version acts as a ceiling — a client supporting
  2025-11-25 was still held at the oldest revision, and anything added since was
  ignored. No version is declared now, so rmcp offers the newest it implements
  and negotiation picks the right one per client.

### Added

- **MCP instructions trimmed by 80%** — ~1,220 tokens to ~240. They had grown
  into a tutorial with worked GraphQL examples, all of which duplicated what
  `schema_sdl` already documents per field. Instructions ride in context for
  every conversation the server is connected to, whether or not it gets used, so
  what stays is only what the schema cannot say for itself: fetch the schema
  first, ask in one nested query rather than looping, collections are
  connections, and always preview before sending.

- **Display titles on the MCP tools.** `graphql` and `schema_sdl` are what a
  client shows in its UI, which reads as "Graphql" and "Schema sdl". They now
  carry `title` — "Fastmail" and "Fastmail schema". Wire names are unchanged, so
  existing prompts and configs keep working. (`title` is a 2025-06-18 field,
  which the protocol cap above was suppressing.)

## 3.1.0

Released 2026-07-25.

### Added

- **`--graphql` and `--graphiql` on `mcp --http`.** The HTTP server can now
  mount a plain GraphQL-over-HTTP endpoint at `/graphql` and the GraphiQL IDE at
  `/`, alongside MCP at `/mcp` on the same port, so the schema can be explored in
  a browser rather than only through an LLM. `/mcp` speaks JSON-RPC, which a
  browser doesn't, hence the separate endpoint. `--browser` opens the IDE once
  the listener is bound. GraphiQL is loaded from a CDN with pinned versions and
  SRI hashes; the page is an Askama template.
- **`--http` now takes an optional address**, defaulting to `127.0.0.1:8080`.
- **Every collection is a connection.** `mailboxes`, `identities`,
  `maskedEmails`, `contacts`, `attachments`, `Mailbox.children` and
  `Thread.emails` now take `first`/`last`/`after`/`before` and expose
  `totalCount`, `pageInfo`, `edges` and `nodes`, with IDs for cursors. Only
  `emails` pages server-side; the rest arrive whole from one call, so their
  `totalCount` is free and a stale cursor errors rather than silently shifting
  the page. `Thread.emails` returns the same `EmailConnection` as the query
  does — `queryState` is null there, since a conversation is not a query.
  Value lists (`from`, `to`, `cc`, `keywords`, `headers`, …) stay plain arrays:
  they belong to the parent and paging them would be ceremony.
- **`cid`, `charset` and `partId` on `Attachment`.** All three already arrived
  with every full email fetch and were discarded. `cid` is the useful one:
  inline images are referenced from the HTML body as `<img src="cid:...">`, so
  without it there is no way to tell which attachment appears where.
- **`Email.sender`** — RFC 5322 Sender, distinct from `From`, set when a message
  was sent on the author's behalf. In the summary property set, so lists carry
  it with no extra call.
- **`Email.headers`** — every raw header in order, for the ones the typed fields
  don't cover (`List-Unsubscribe`, `Received`, `Authentication-Results`). On the
  full property set, so it resolves lazily and batched like the bodies.
- **`Mailbox.myRights` and `Mailbox.isSubscribed`** — what the account may
  actually do in a folder, so a move or flag change can be checked in advance
  rather than failing at the write.
- **Introspection over `/graphql` needs no Fastmail token.** A query whose
  top-level selections are all introspection fields is answered from the schema
  without authenticating or touching the network, so GraphiQL's docs,
  autocomplete and explorer work before credentials do — otherwise a bad token
  leaves you with an IDE that cannot describe the API you are trying to explore.
  Anything selecting a real field, mixing introspection with real fields, or
  hiding behind a fragment takes the normal authenticated path.

### Changed

- **`mcp --http` falls back to local credentials when a request sends no
  `X-Fastmail-Token`.** Previously the HTTP transport had no fallback at all and
  every request needed the header, which made running it locally awkward. The
  header still wins where present, and the fallback is best-effort — a hosted
  deployment ships no config or `FASTMAIL_API_TOKEN`, so it stays absent there
  and per-request auth is unchanged. Note the consequence: binding a non-loopback
  address on a machine that _does_ have credentials now serves them to anything
  that can reach the port.

- **Full nesting across the GraphQL graph.** Every logical edge is now
  traversable, so a client can fetch emails, bodies and attachment content in a
  single query instead of looping:
  - `Query.mailbox(name:)` — look up one folder by name or role.
  - `Mailbox.emails(limit:)`, `Mailbox.parent`, `Mailbox.children` — navigate
    from a folder into its contents and around the folder tree.
  - `Email.thread` — the whole conversation from any email.
  - `Email.mailboxes` — the folders an email lives in, resolved from `mailboxIds`.
  - `Thread.id`.
- **DataLoader batching for every lazily-resolved field.** Bodies, attachment
  metadata, threads, mailboxes and blob downloads are fetched through
  request-scoped DataLoaders, so resolvers that run concurrently collapse into
  one batched API call. Selecting `textBody` on a page of 25 emails costs one
  extra `Email/get` rather than 25 — and repeating an ID within a query is free.
  Attachment blobs, which have no batch endpoint, are downloaded concurrently
  instead of one at a time.
- **Query depth and complexity limits** (depth 15; nested lists priced by page
  size). The graph now contains cycles by design, so unbounded queries are
  rejected during validation, before any API call is made.

- **Composable `EmailFilter`.** Filters are now a tree mirroring JMAP's
  `FilterOperator` (RFC 8620 §5.5) instead of a flat argument list: scalar
  fields on one filter are AND-ed, and `and` / `or` / `not` nest arbitrarily, so
  a single query can express "unread, from either address, but not in Archive".
  Mailbox names and roles are resolved to IDs at every depth of the tree in one
  `Mailbox/get`. The same input type is accepted everywhere emails appear —
  on `Mailbox.emails` it is AND-ed with the mailbox.
- **Sorting** via `sort: [EmailSort!]`, over `receivedAt`, `sentAt`, `size`,
  `subject`, `from` and `to`, with tie-breakers. Previously hardcoded to
  newest-first.
- **Relay connections with anchor-based pagination.** Email lists return
  `EmailConnection` with `edges`/`nodes`, `pageInfo`, `totalCount`, `position`
  and `queryState`. **Cursors are email IDs**, mapped onto JMAP's `anchor` /
  `anchorOffset`: a positional cursor shifts every time mail arrives, so page 2
  would re-show or skip messages, whereas an anchor names a specific message and
  stays correct. They also stay legible for a model composing the follow-up
  query — the cursor is an ID it has already seen. `last` without `before`
  becomes a negative `position`, which JMAP counts from the end, so "the last N"
  is one call and needs no total. A cursor whose email has been deleted or no
  longer matches yields a clear "restart pagination" error rather than silently
  wrong results. Page size is capped at 100; conflicting `first`+`last` or
  `after`+`before` are rejected.
- **The full JMAP filter and sort surface.** `EmailFilter` now mirrors
  `FilterCondition` (RFC 8621 §4.4.1) field for field, adding
  `inMailboxOtherThan`, `allInThreadHaveKeyword`, `someInThreadHaveKeyword`,
  `noneInThreadHaveKeyword` and raw `header` matching. `EmailSort` adds the
  keyword comparators (`hasKeyword`, `allInThreadHaveKeyword`,
  `someInThreadHaveKeyword`) plus `collation`; comparators that require a
  `keyword` — and those that reject one — are validated before any API call.
- **Counts without fetching.** `totalCount` maps to JMAP's `calculateTotal`,
  which costs the server real work, so it is requested only when the field is
  selected. A query selecting _only_ `totalCount` issues one `Email/query` and
  fetches no emails at all — `{ emails(filter: {unread: true}) { totalCount } }`
  answers "how many?" without transferring a single message.
- **`collapseThreads`** on every email list, for a conversation view.

### Changed

- **`emails` and `searchEmails` return `Email` instead of `EmailSummary`.**
  `EmailSummary` was a dead end — reaching a body or an attachment meant a
  separate `email(id:)` round trip per result. `Email` is a superset of its
  fields under the same names, so existing queries are unaffected; the extra
  fields simply resolve lazily now. The `EmailSummary` type is gone from the
  schema.
- **`emails(mailbox:, limit:)` is now `emails(filter:, sort:, first:, after:, …)`**
  returning a connection. `searchEmails` is deprecated — it remains as a shim
  that maps each of its flat arguments onto one leaf of an `EmailFilter`, and
  also returns a connection.
- List and search results now also carry `blobId`, `sentAt`, `bcc` and `replyTo`
  without a second fetch.
- `thread(emailId:)` returns emails with attachment metadata, which it
  previously omitted.

### Fixed

- **List results now preserve the requested sort order.** `Email/get` makes no
  ordering guarantee, but the results were returned in whatever order the server
  sent them; they are now re-ordered to match the `Email/query` result. Affects
  the `list` and `search` CLI commands as well as GraphQL.

### Docs

- README: comparison table against Fastmail's official MCP server — positions
  `fastmail-cli` as the self-hosted CLI+MCP alternative (masked email,
  attachment text extraction, spam training, self-custody) vs the hosted
  official server (zero-setup, OAuth, and a wider suite: calendar, notes, org
  directory).

## 3.0.0

Released 2026-07-24.

Hosted MCP: `fastmail-cli` can now run as a remote MCP backend behind an OAuth
gateway ([`jaritanet-mcp-gateway`](https://github.com/radiosilence/jaritanet-mcp-gateway)),
in addition to the unchanged local stdio mode.

### Added

- **Streamable HTTP transport for the MCP server** (`fastmail-cli mcp --http <addr>`): serves MCP at `/mcp` over HTTP instead of stdio, for remote/multi-tenant hosting. The Fastmail token is resolved **per request** from the `X-Fastmail-Token` header (set by a trusted upstream) rather than baked in at startup; stdio mode is unchanged and still uses the config/env token. Authenticated JMAP clients are cached per token. The raw HTTP transport trusts the header unconditionally and must sit behind an auth layer.
- **Library crate**: the crate now exposes a `lib.rs` surface (JMAP client, GraphQL layer, MCP server) so a hosted service can link the machinery directly instead of shelling out to the binary. The CLI binary is unchanged.
- **Container image** (`ghcr.io/radiosilence/fastmail-cli`): default command runs `mcp --http`, for use as a gateway backend. Multi-arch (amd64/arm64).

### Fixed

- **DNS-rebinding Host allowlist disabled in `--http` mode**: rmcp's streamable-HTTP server rejects a proxied `Host` (e.g. an internal service name) with `403 Forbidden: Host header is not allowed`. Rebinding protection guards browsers hitting a localhost MCP directly — irrelevant for a proxied, non-browser-facing backend where the proxy is the security boundary — so it's disabled for this transport.

### Changed

- Dependency updates via `cargo update` (Cargo.lock only).

### Note

Bumped to a major version because the MCP server gained a new transport and a
public library surface; the stdio CLI behaviour is backward-compatible.

## 2.2.2

Released 2026-04-18.

### Changed

- **NonceStore is now bounded** ([#27](https://github.com/radiosilence/fastmail-cli/pull/27)): 15-minute TTL per nonce and a hard cap of 256 outstanding nonces. Closes [#25](https://github.com/radiosilence/fastmail-cli/issues/25) — follow-up from the v2.2.1 security audit.
- **Dep bumps**: `kreuzberg` 4.4 → 4.8, `toml` 0.8 → 1.1, `rmcp` 0.12 → 1.5, `schemars` 0.8 → 1.2. The rmcp 1.0 `#[non_exhaustive]` model-struct fallout moved `get_info()` onto the builder API (`ServerInfo::new().with_*()` instead of struct literals) — cleaner read, same behaviour.

## 2.2.1

Released 2026-04-18.

### Fixed

- **Reply-all preview divergence (B1)** — The MCP `replyToEmail` mutation's PREVIEW path never consulted `reply_all` when building recipients, so calling it with `all: true` showed only the original sender in `To` and whatever the user explicitly passed as `cc`. Meanwhile the send path in `reply_email` expanded reply-all correctly. This had two knock-on effects: (1) the preview lied about who would actually receive the email, and (2) a user who "fixed" the under-reported preview by passing missing recipients as explicit `cc` could produce a duplicate-send, because those same addresses would also be expanded into `To` by the send path at CONFIRM time. Extracted `jmap::expand_reply_recipients` as a shared pure function used by both preview and send; the function now also deduplicates by lowercase email and strips from `Cc` anything already present in `To`, closing the duplicate-send window regardless of how the paths evolve. 9 unit tests cover reply-all expansion, me-filtering (case-insensitive), dedup, and the exact overlap scenario from the bug report.

### Security

- **Attachment path traversal (C1)** — `fastmail-cli download` wrote attachments to `Path::new(out_dir).join(attachment.name)`, where `attachment.name` is chosen by the email sender. A name of `../../etc/cron.d/pwn` escaped the output directory via relative traversal; an absolute name like `/etc/cron.d/pwn` replaced the base path outright because `Path::join` discards the base when the joined segment is absolute. A malicious email could write arbitrary files on any recipient who ran the `download` subcommand. Filenames are now run through `util::sanitize_filename`, which strips path separators, NUL/control bytes, and Windows-reserved stems (CON/PRN/NUL/COM1-9/LPT1-9). Writes use `OpenOptions::create_new(true)`, so silent overwrites and symlink-pre-placement attacks at the target path are also refused.
- **CardDAV URL injection (C2)** — `list_addressbooks()` interpolated the raw username into `/dav/addressbooks/user/{}/` without percent-encoding. Misconfigured usernames containing `/`, `?`, `#`, or `%` produced malformed URLs that could target a different CardDAV endpoint. Now percent-encoded with an explicit path-segment set.
- **Token file TOCTOU (H1)** — `Config::save()` ran `fs::write(path, token)` followed by `fs::set_permissions(0o600)`, leaving a window where the token file was readable under the default umask. The write is now atomic: the token is written to a sibling `.tmp` file opened with `OpenOptions::mode(0o600).create_new(true)`, then `rename()`d over the target. The parent directory is created with `DirBuilder::mode(0o700)`.
- **Symlinked config path (H2)** — `fs::write` followed symlinks at the config file path. A hostile program with write access to `~/.config/fastmail-cli/` could pre-place a symlink redirecting the token write. `save()` now checks `symlink_metadata()` and refuses to write if the target is a symlink.
- **Token in argv (H3)** — `fastmail-cli auth YOUR_TOKEN` exposed the token to `ps`, shell history, and the process environment. The token argument is now optional; when omitted it is read from stdin (with a TTY prompt). The positional form is retained for backward compatibility.
- **URL template substitution bleed (M1)** — `download_blob` and `upload_blob` built URLs by chaining `str::replace`, which would recursively substitute a template-like value into a later placeholder. Replaced with a single-pass `apply_url_template` helper. Defense-in-depth — no live bug, all current inputs are trusted — but it future-proofs the code against trust-boundary changes.
- **Stateless compose confirmation (M3)** — The MCP `sendEmail` / `replyToEmail` / `forwardEmail` PREVIEW→CONFIRM flow used a `DefaultHasher` of the params as the confirmation token, which was a signature rather than a nonce — any caller who knew the params could produce a valid token without ever calling PREVIEW. Replaced with a random UUIDv4 nonce issued on PREVIEW, stored server-side, and consumed one-shot on CONFIRM/DRAFT with a params-fingerprint check so tampering between PREVIEW and CONFIRM is detected.
- **`InvalidToken` variant footgun (M4)** — The variant held `String`, inviting future contributors to embed the actual token in the error payload for "better debug output". Narrowed to `&'static str` so only compile-time literals can be passed.
- **`rustls-webpki` name-constraint bypass** — Transitive upgrade to 0.103.12 via dependency bumps, fixing [RUSTSEC-2026-0098](https://rustsec.org/advisories/RUSTSEC-2026-0098) and [RUSTSEC-2026-0099](https://rustsec.org/advisories/RUSTSEC-2026-0099).

### Fixed

- **Reply-all preview divergence (B1)** — The MCP `replyToEmail` PREVIEW path computed recipients differently from the actual send path, under-reporting who would be emailed. The natural workaround of sending twice could deliver duplicate emails. Extracted `expand_reply_recipients` as a shared pure function with dedupe-by-lowercase-email; preview and send now share one recipient list.

### Changed

- `auth` CLI arg is now `Option<String>` (backward compatible — the positional form still works).

Security audit contributed by [@dylanbyars](https://github.com/dylanbyars) ([#23](https://github.com/radiosilence/fastmail-cli/pull/23)).

## 2.2.0

Released 2026-04-11.

### Added

- **Contact CRUD** ([#17](https://github.com/radiosilence/fastmail-cli/issues/17)): `contacts create`, `contacts update`, `contacts delete` CLI commands for managing contacts via CardDAV.
- **GraphQL contact mutations**: `createContact`, `updateContact`, `deleteContact` mutations in the MCP server, so AI assistants can manage contacts too.
- **`ContactFields` struct**: Replaces positional args for contact write operations, keeping clippy happy and the API clean.
- **vCard builder**: `build_vcard()` generates vCard 3.0 strings with proper `N`/`FN`/`EMAIL`/`TEL`/`ORG`/`TITLE`/`NOTE` properties.
- **4 new tests**: vCard building, roundtrip parsing, UID generation.

### Changed

- `contacts` CLI subcommand now has `create`, `update`, `delete` subcommands alongside existing `list` and `search`.
- Update merges fields: only provided fields are overwritten, existing fields are preserved.
- Delete requires `-y` confirmation flag (consistent with `masked delete` and `spam`).

## 2.1.0

Released 2026-04-11.

### Added

- **HTML email body**: `--html-body` (inline) and `--html-file` (from file) flags on send, reply, and forward ([#20](https://github.com/radiosilence/fastmail-cli/pull/21)). JMAP assembles multipart/alternative automatically when both text and HTML are provided.
- **File attachments**: `--attachment` / `-a` flag (repeatable) on send, reply, and forward. Files are uploaded as blobs via JMAP's upload endpoint and attached with proper multipart/mixed MIME tree.
- **`upload_blob` JMAP method**: POST raw bytes to Fastmail's upload endpoint, returns a `blobId` for use in email composition.
- **GraphQL `html_body` parameter**: `sendEmail`, `replyToEmail`, and `forwardEmail` mutations accept optional HTML body content. Previews indicate when HTML is included.
- **Comprehensive test suite**: 55 tests covering body structure construction (all 4 JMAP modes), upload_blob with wiremock mocks, attachment loading, HTML resolution, and identity selection.

### Changed

- **Refactored body construction**: Extracted `apply_body_structure` pure function from `create_and_submit_email` — handles plain text, text+HTML (multipart/alternative), and attachments (multipart/mixed with nested alternative) in a single code path. Eliminated duplicated body/cc/bcc logic across compose methods.
- **Better upload error handling**: `upload_blob` now reports actual HTTP status and error body for 4xx failures instead of a confusing "missing blobId" message.
- `bodyValues` keys changed from `"body"` to `"textBody"` / `"htmlBody"` for clarity.
- Pinned GitHub Actions to commit SHAs.

## 2.0.1

Released 2026-03-26.

### Fixed

- **Silent send failures**: EmailSubmission/set response is now checked — previously, email creation could succeed but submission could silently fail
- **Forward body extraction**: Fixed HashMap iteration ordering bug where forwarded email body could pick the wrong body part; now uses text_body parts correctly
- **Output::print panic**: Replaced `.unwrap()` with proper error handling when JSON serialization fails
- **Unsafe env var manipulation**: Removed `unsafe` blocks in config tests that used deprecated `std::env::set_var`/`remove_var`

### Changed

- **MCP confirmation tokens**: `sendEmail`, `replyToEmail`, `forwardEmail` mutations now return a `confirmationToken` from PREVIEW that must be passed to CONFIRM/DRAFT — prevents accidental sends without preview
- **Commit Cargo.lock**: Removed from `.gitignore` — binary crates should have reproducible builds
- **Mailbox caching**: `list_mailboxes` result cached after first fetch, avoiding redundant API calls during compose operations
- **Deduplicated send/reply/forward**: Extracted `create_and_submit_email` helper with `EmailDraft` struct (~80 lines removed)
- **XML parsing**: Replaced hand-rolled string-splitting XML parser with `roxmltree` for CardDAV responses
- **vCard parsing**: Added RFC 6350 line unfolding and quoted-printable decoding for contact names/fields
- **account_id() helper**: Extracted repeated 3-line `session()?.primary_account_id().ok_or(...)` pattern into a single helper method
- **Renamed `md5_hash` → `hash_id`**: The function uses SipHash (DefaultHasher), not MD5 — name was misleading
- **Removed `#[allow(dead_code)]`** on `impl Email` — removed unused `sender_display` method
- **Use Display trait**: Forward email sender formatting now uses `EmailAddress::Display` instead of manual format logic

## 2.0.0

Released 2026-03-22.

### Breaking

- **MCP interface replaced**: 18 individual tools collapsed into 2 GraphQL tools (`schema_sdl` + `graphql`). LLM clients must update to use GraphQL queries/mutations instead of calling tools by name.
- Removed `format.rs` — GraphQL returns structured JSON; formatting is now the LLM's responsibility.
- All MCP request structs (`ListEmailsRequest`, `SearchEmailsRequest`, `SendEmailRequest`, etc.) removed.

### Added

- `async-graphql` schema covering all previous operations: queries (mailboxes, emails, search, threads, identities, attachments, masked emails, contacts) and mutations (send, reply, forward, move, mark read, mark spam, masked email CRUD).
- `schema_sdl` tool — returns full GraphQL SDL for LLM introspection.
- `graphql` tool — executes arbitrary queries/mutations with optional JSON variables.
- **Nested attachment resolution** — `Email.attachments` returns `Attachment` objects with a lazy `content` field. Query `{ email(id: "x") { subject attachments { name content { textContent base64Content } } } }` to fetch email + attachment data in a single round trip.
- **Full thread content** — `thread` query returns complete `Email` objects (not summaries), so the LLM gets full body + attachments for entire conversations.
- `Identity` type now exposes `textSignature`, `htmlSignature`, `replyTo`, and `bcc`.
- `Email` type exposes `keywords` field for raw flag access.
- `Thread` type for thread queries (returns sorted emails + count).
- Structured `ComposeResult` and `Status` types replace text-formatted responses.
- `SendAction` and `SpamAction` enums exposed as GraphQL input enums.

### Changed

- MCP server instructions updated with GraphQL query examples.
- README MCP section rewritten for the two-tool pattern.
- Token-efficient: LLM fetches schema once, then composes exactly the queries it needs.

### Fixed

- Pin kreuzberg to ~4.4 — 4.5.3 has compile errors with `pdf` feature (filed upstream: kreuzberg-dev/kreuzberg#550).

## 1.8.1

Released 2026-03-20.

### Fixed

- Reply-all no longer silently drops all recipients when sender email is empty string
- Drafts now always attempt identity resolution via `--from` and skip gracefully on failure
- Drafts now receive both `$draft` and `$seen` keywords (previously only `$draft`)

### Changed

- `SendAction` is now a proper enum (`preview`/`confirm`/`draft`) instead of a bare string — improves MCP type safety
- `ComposeParams` struct eliminates `clippy::too_many_arguments` across send/reply/forward; removed all `#[allow]` attributes
- Shared `ComposeContext` helper deduplicates ~50 lines of branching in send/reply/forward
- CLI JSON output now includes `"status": "draft"` or `"status": "sent"` to differentiate results
- MCP preview text for send/reply/forward now mentions `action='draft'` option

Thanks to [@thrawny](https://github.com/thrawny) (Jonas Lergell) for the original PR (#9).

## 1.8.0

Released 2026-02-27.

### Added

- `--from` flag on send, reply, and forward to choose which identity/alias to send from
- `list identities` command to view available sender identities
- `list_identities` MCP tool
- Identity selection tests (`pick_identity`)

### Changed

- Identity resolution extracted into testable pure function

Thanks to [@bgilly](https://github.com/bgilly) for the original PR (#6).

## 1.7.2

Released 2026-02-27.

### Fixed

- Read-only API tokens no longer crash with "error decoding response body" — capabilities are filtered against the session
- Send/reply/forward fail fast with actionable error when token lacks submission capability
- Masked email operations fail fast when token lacks maskedemail capability
- Non-JSON API error responses (e.g. 400 from disallowed capabilities) are now surfaced instead of generic parse failures

### Changed

- Capabilities are computed once at authentication, not on every request
- `require_capability` is now generic — used for both submission and masked email checks

Thanks to [@kylehowells](https://github.com/kylehowells) for the original PR (#4).

## 1.7.0

Released 2026-01-11.

### Changed

- Text extraction now uses [kreuzberg](https://github.com/kreuzberg-dev/kreuzberg) - supports 56 formats
- No longer requires system tools (textutil/antiword) for DOC files
- Added language detection for extracted text

### Supported Formats

Documents (PDF, DOC, DOCX, ODT, RTF), Spreadsheets (XLS, XLSX, ODS, CSV), Presentations (PPT, PPTX), eBooks (EPUB, FB2), Markup (HTML, XML, Markdown, RST, Org), Data (JSON, YAML, TOML), Email (EML, MSG), Archives (ZIP, TAR, GZ, 7z), Academic (BibTeX, LaTeX, Typst, Jupyter notebooks)

## 1.6.0

Released 2026-01-11.

### Changed

- **Breaking:** Config file moved from `~/.fastmail-cli/config.json` to `~/.config/fastmail-cli/config.toml`
- Config now uses TOML format with `[core]` and `[contacts]` sections

### Migration

Old config:

```json
{ "api_token": "...", "username": "...", "app_password": "..." }
```

New config (`~/.config/fastmail-cli/config.toml`):

```toml
[core]
api_token = "..."

[contacts]
username = "..."
app_password = "..."
```

## 1.5.0

Released 2026-01-11.

### Added

- Contacts support via CardDAV (`contacts list`, `contacts search`)
- `search_contacts` MCP tool for Claude to look up email addresses by name
- `FASTMAIL_USERNAME` and `FASTMAIL_APP_PASSWORD` env vars for CardDAV auth

### Notes

- CardDAV requires an app password - Fastmail's API tokens only work for JMAP
- Generate app password at Fastmail Settings > Privacy & Security > Integrations > App passwords

## 1.4.1

Released 2026-01-11.

### Fixed

- Sending emails no longer leaves a draft behind - emails are created directly in Sent folder

## 1.4.0

Released 2026-01-11.

### Added

- MCP server (`fastmail-cli mcp`) for Claude Desktop integration
- 16 MCP tools: email CRUD, search, attachments, masked emails
- `mark-read` command to mark emails as read/unread
- `--max-size` flag for download command (resize images)
- `FASTMAIL_API_TOKEN` env var support (works for both CLI and MCP)
- Automatic image resizing for MCP attachments (stays under Claude's 1MB limit)
- Automatic text extraction for MCP attachments (PDF, DOCX, DOC)

### Changed

- Consolidated text extraction and image processing into shared utilities
- Removed tesseract/OCR dependency (send images to Claude instead)

## 1.3.0

Released 2026-01-11.

### Added

- `thread` command to view all emails in a conversation
- Full JMAP filter support for search command
- Search flags: `--text`, `--from`, `--to`, `--cc`, `--bcc`, `--subject`, `--body`
- Search flags: `--mailbox`, `--has-attachment`, `--min-size`, `--max-size`
- Search flags: `--before`, `--after`, `--unread`, `--flagged`

### Changed

- Search now uses explicit flags instead of query string parsing

## 1.2.0

Released 2026-01-11.

### Added

- Image OCR via tesseract (jpg, png, gif, tiff, webp, bmp)
- `--format json` for attachment text extraction
- PDF extraction via `pdf-extract` (pure Rust)
- DOCX extraction via `docx-lite` (pure Rust)
- DOC extraction via `textutil` (macOS) / `antiword` / `catdoc`

## 1.1.0

Released 2026-01-11.

### Added

- Feature table in README

## 1.0.0

Released 2026-01-11.

### Added

- Masked email support (`masked list`, `create`, `enable`, `disable`, `delete`)
- `https://www.fastmail.com/dev/maskedemail` JMAP capability

## 0.4.0

Released 2026-01-11.

### Added

- `reply` command with proper threading (In-Reply-To, References headers)
- `forward` command with message attribution
- `--all` flag for reply-all
- CC/BCC support on reply and forward

## 0.3.0

Released 2026-01-10.

### Added

- Shell completions (bash, zsh, fish, powershell)
- `completions` command

## 0.2.0

Released 2026-01-10.

### Added

- `download` command for attachments
- Blob download via JMAP

## 0.1.0

Released 2026-01-10.

### Added

- Initial release
- Authentication with API token
- List mailboxes and emails
- Get email details with body
- Search emails
- Send email with CC/BCC
- Move emails between mailboxes
- Mark as spam
- JSON output for all commands
- GitHub Actions CI/CD with automatic releases
