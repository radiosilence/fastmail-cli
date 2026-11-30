use clap::{CommandFactory, Parser, Subcommand};
use clap_complete::{Shell, generate};
use fastmail_cli::models::Output;
use fastmail_cli::{commands, extract, jmap, mcp, util};
use std::io;
use tracing_subscriber::EnvFilter;

const DEFAULT_HTTP_ADDR: &str = "127.0.0.1:8080";

/// Build ComposeParams with resolved HTML and loaded attachments.
fn build_compose_params<'a>(
    cc: Option<&'a str>,
    bcc: Option<&'a str>,
    from: Option<&'a str>,
    draft: bool,
    html_body: Option<String>,
    html_file: Option<String>,
    attachment_paths: &[String],
) -> anyhow::Result<jmap::ComposeParams<'a>> {
    let resolved_html = util::resolve_html(html_body, html_file)?;
    let attachments: Vec<jmap::AttachmentData> = attachment_paths
        .iter()
        .map(|p| util::load_attachment(p))
        .collect::<anyhow::Result<Vec<_>>>()?;
    Ok(jmap::ComposeParams {
        send_at: None,
        cc: cc.map(util::parse_addresses).unwrap_or_default(),
        bcc: bcc.map(util::parse_addresses).unwrap_or_default(),
        from,
        draft,
        html_body: resolved_html,
        attachments,
    })
}

#[derive(Parser)]
#[command(name = "fastmail")]
#[command(version, about = "CLI for Fastmail's JMAP API", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Authenticate with Fastmail API token
    Auth {
        /// API token from Fastmail settings. If omitted, the token is read from
        /// stdin so it doesn't appear in `ps`, shell history, or the environment.
        token: Option<String>,
    },

    /// List resources
    #[command(subcommand)]
    List(ListCommands),

    /// Get a specific email by ID
    Get {
        /// Email ID
        email_id: String,
    },

    /// Stream newly arrived emails as newline-delimited JSON, until interrupted
    Watch {
        /// Only report mail landing in this mailbox (name or role)
        #[arg(short, long)]
        mailbox: Option<String>,

        /// Include bodies and attachment metadata, not just summaries
        #[arg(long)]
        full: bool,

        /// Check every N seconds (at least 10) instead of holding a push
        /// connection open
        #[arg(long, value_name = "SECONDS")]
        poll: Option<u64>,
    },

    /// Get all emails in a thread/conversation
    Thread {
        /// Email ID (will fetch entire thread this email belongs to)
        email_id: String,
    },

    /// Search emails with JMAP filters
    Search {
        /// Full-text search (from, to, cc, bcc, subject, body)
        #[arg(short, long)]
        text: Option<String>,

        /// Filter by From header
        #[arg(long)]
        from: Option<String>,

        /// Filter by To header
        #[arg(long)]
        to: Option<String>,

        /// Filter by Cc header
        #[arg(long)]
        cc: Option<String>,

        /// Filter by Bcc header
        #[arg(long)]
        bcc: Option<String>,

        /// Filter by Subject
        #[arg(long)]
        subject: Option<String>,

        /// Filter by body content
        #[arg(long)]
        body: Option<String>,

        /// Filter by mailbox name
        #[arg(short, long)]
        mailbox: Option<String>,

        /// Only emails with attachments
        #[arg(long)]
        has_attachment: bool,

        /// Minimum email size in bytes
        #[arg(long)]
        min_size: Option<u32>,

        /// Maximum email size in bytes
        #[arg(long)]
        max_size: Option<u32>,

        /// Emails received before date (ISO 8601, e.g., 2024-01-01)
        #[arg(long)]
        before: Option<String>,

        /// Emails received on or after date (ISO 8601, e.g., 2024-01-01)
        #[arg(long)]
        after: Option<String>,

        /// Only unread emails
        #[arg(long)]
        unread: bool,

        /// Only flagged/starred emails
        #[arg(long)]
        flagged: bool,

        /// Maximum results
        #[arg(short, long, default_value = "50")]
        limit: u32,
    },

    /// Send an email
    Send {
        /// Recipient(s), comma-separated
        #[arg(long)]
        to: String,

        /// Subject line
        #[arg(long)]
        subject: String,

        /// Email body (plain text)
        #[arg(long)]
        body: String,

        /// CC recipient(s), comma-separated
        #[arg(long)]
        cc: Option<String>,

        /// BCC recipient(s), comma-separated
        #[arg(long)]
        bcc: Option<String>,

        /// In-Reply-To message ID (for threading)
        #[arg(long)]
        reply_to: Option<String>,

        /// Send from a specific identity (email address). Use `list identities` to see available.
        #[arg(long)]
        from: Option<String>,

        /// Save as draft instead of sending
        #[arg(long)]
        draft: bool,

        /// HTML body content
        #[arg(long, conflicts_with = "html_file")]
        html_body: Option<String>,

        /// Path to HTML file for email body
        #[arg(long, conflicts_with = "html_body")]
        html_file: Option<String>,

        /// File attachment (repeatable)
        #[arg(long = "attachment", short = 'a', action = clap::ArgAction::Append)]
        attachments: Vec<String>,
    },

    /// Move email to a mailbox
    Move {
        /// Email ID
        email_id: String,

        /// Destination mailbox name
        #[arg(long)]
        to: String,
    },

    /// Mark email as spam
    Spam {
        /// Email ID
        email_id: String,

        /// Skip confirmation
        #[arg(short = 'y', long)]
        yes: bool,
    },

    /// Mark email as not spam: back to the inbox, flagged $notjunk
    NotSpam {
        /// Email ID
        email_id: String,
    },

    /// List every sender with an unsubscribe header, most prolific first
    Lists {
        /// Most emails to scan, newest first
        #[arg(long, default_value_t = 10_000)]
        limit: usize,

        /// Only mail received on or after this date (YYYY-MM-DD)
        #[arg(long)]
        after: Option<String>,
    },

    /// Unsubscribe from the mailing list an email came from (one-click or mailto)
    Unsubscribe {
        /// Email ID (the newest from the list works best)
        email_id: String,

        /// Skip confirmation
        #[arg(short = 'y', long)]
        yes: bool,
    },

    /// Mark email as read or unread
    MarkRead {
        /// Email ID
        email_id: String,

        /// Mark as unread instead of read
        #[arg(long)]
        unread: bool,
    },

    /// Download attachments from an email
    Download {
        /// Email ID
        email_id: String,

        /// Output directory (default: current directory)
        #[arg(short, long)]
        output: Option<String>,

        /// Output format: raw (save files) or json (extract text)
        #[arg(short, long)]
        format: Option<String>,

        /// Max size for images (e.g., 500K, 1M). Images larger than this are resized.
        #[arg(long)]
        max_size: Option<String>,
    },

    /// Reply to an email
    Reply {
        /// Email ID to reply to
        email_id: String,

        /// Reply body (plain text)
        #[arg(long)]
        body: String,

        /// Reply to all recipients
        #[arg(long)]
        all: bool,

        /// Additional CC recipient(s), comma-separated
        #[arg(long)]
        cc: Option<String>,

        /// BCC recipient(s), comma-separated
        #[arg(long)]
        bcc: Option<String>,

        /// Send from a specific identity (email address). Use `list identities` to see available.
        #[arg(long)]
        from: Option<String>,

        /// Save as draft instead of sending
        #[arg(long)]
        draft: bool,

        /// HTML body content
        #[arg(long, conflicts_with = "html_file")]
        html_body: Option<String>,

        /// Path to HTML file for email body
        #[arg(long, conflicts_with = "html_body")]
        html_file: Option<String>,

        /// File attachment (repeatable)
        #[arg(long = "attachment", short = 'a', action = clap::ArgAction::Append)]
        attachments: Vec<String>,
    },

    /// Forward an email
    Forward {
        /// Email ID to forward
        email_id: String,

        /// Recipient(s), comma-separated
        #[arg(long)]
        to: String,

        /// Message to include before forwarded content
        #[arg(long, default_value = "")]
        body: String,

        /// CC recipient(s), comma-separated
        #[arg(long)]
        cc: Option<String>,

        /// BCC recipient(s), comma-separated
        #[arg(long)]
        bcc: Option<String>,

        /// Send from a specific identity (email address). Use `list identities` to see available.
        #[arg(long)]
        from: Option<String>,

        /// Save as draft instead of sending
        #[arg(long)]
        draft: bool,

        /// HTML body content
        #[arg(long, conflicts_with = "html_file")]
        html_body: Option<String>,

        /// Path to HTML file for email body
        #[arg(long, conflicts_with = "html_body")]
        html_file: Option<String>,

        /// File attachment (repeatable)
        #[arg(long = "attachment", short = 'a', action = clap::ArgAction::Append)]
        attachments: Vec<String>,
    },

    /// Generate shell completions
    Completions {
        /// Shell to generate completions for
        #[arg(value_enum)]
        shell: Shell,
    },

    /// Manage masked email addresses
    #[command(subcommand)]
    Masked(MaskedCommands),

    /// Manage contacts via CardDAV
    #[command(subcommand)]
    Contacts(ContactsCommands),

    /// Run as MCP (Model Context Protocol) server for Claude integration
    Mcp {
        /// Serve MCP over streamable HTTP at /mcp instead of stdio, on this
        /// address (default 127.0.0.1:8080). The `X-Fastmail-Token` header
        /// overrides the configured token per request, which is how a hosted
        /// deployment serves many users.
        #[arg(
            long,
            value_name = "ADDR",
            num_args = 0..=1,
            default_missing_value = DEFAULT_HTTP_ADDR,
        )]
        http: Option<String>,

        /// Serve plain GraphQL-over-HTTP at /graphql
        #[arg(long)]
        graphql: bool,

        /// Serve the GraphiQL IDE at /, and the /graphql it talks to
        #[arg(long)]
        graphiql: bool,

        /// Open the GraphiQL IDE in your browser once listening (implies
        /// --graphiql)
        #[arg(long)]
        browser: bool,

        /// Also answer requests addressed to this host, beside the bind
        /// address and localhost; repeat it, or separate hosts with commas.
        /// Any other Host is refused, against DNS rebinding, so a proxy that
        /// forwards its own (a service name) must be named here.
        #[arg(
            long = "allowed-host",
            value_name = "HOST",
            env = "FASTMAIL_MCP_ALLOWED_HOSTS",
            value_delimiter = ','
        )]
        allowed_hosts: Vec<String>,
    },
}

#[derive(Subcommand)]
enum MaskedCommands {
    /// List all masked email addresses
    List,

    /// Create a new masked email address
    Create {
        /// Domain this masked email is for (e.g., https://example.com)
        #[arg(long)]
        domain: Option<String>,

        /// Description for the masked email
        #[arg(long)]
        description: Option<String>,

        /// Custom prefix for the email address (max 64 chars, a-z/0-9/underscore)
        #[arg(long)]
        prefix: Option<String>,
    },

    /// Enable a masked email address
    Enable {
        /// Masked email ID
        id: String,
    },

    /// Disable a masked email address
    Disable {
        /// Masked email ID
        id: String,
    },

    /// Delete a masked email address
    Delete {
        /// Masked email ID
        id: String,

        /// Skip confirmation
        #[arg(short = 'y', long)]
        yes: bool,
    },
}

#[derive(Subcommand)]
enum ListCommands {
    /// List mailboxes (folders)
    Mailboxes,

    /// List emails in a mailbox
    Emails {
        /// Mailbox name (default: INBOX)
        #[arg(short, long, default_value = "INBOX")]
        mailbox: String,

        /// Maximum results
        #[arg(short, long, default_value = "50")]
        limit: u32,
    },

    /// List sender identities (for use with --from)
    Identities,
}

#[derive(Subcommand)]
enum ContactsCommands {
    /// List all contacts
    List,

    /// Search contacts by name or email
    Search {
        /// Search query
        query: String,
    },

    /// Create a new contact
    Create {
        /// Full name
        #[arg(long)]
        name: String,

        /// Email address(es), comma-separated
        #[arg(long)]
        email: Option<String>,

        /// Phone number(s), comma-separated
        #[arg(long)]
        phone: Option<String>,

        /// Organization/company
        #[arg(long)]
        organization: Option<String>,

        /// Job title
        #[arg(long)]
        title: Option<String>,

        /// Notes
        #[arg(long)]
        notes: Option<String>,
    },

    /// Update an existing contact
    Update {
        /// Contact ID
        contact_id: String,

        /// Full name
        #[arg(long)]
        name: Option<String>,

        /// Email address(es), comma-separated (replaces existing)
        #[arg(long)]
        email: Option<String>,

        /// Phone number(s), comma-separated (replaces existing)
        #[arg(long)]
        phone: Option<String>,

        /// Organization/company
        #[arg(long)]
        organization: Option<String>,

        /// Job title
        #[arg(long)]
        title: Option<String>,

        /// Notes
        #[arg(long)]
        notes: Option<String>,
    },

    /// Delete a contact
    Delete {
        /// Contact ID
        contact_id: String,

        /// Skip confirmation
        #[arg(short = 'y', long)]
        yes: bool,
    },
}

fn main() -> std::process::ExitCode {
    // Before a runtime, config or logging exists: the worker child's stdout is
    // its result, and it is handed nothing but its input.
    let mut args = std::env::args_os().skip(1);
    if args.next().as_deref() == Some(std::ffi::OsStr::new(extract::CHILD_ARG)) {
        let rest: Vec<String> = args.map(|a| a.to_string_lossy().into_owned()).collect();
        return extract::run_child(&rest);
    }
    extract::isolate();

    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .expect("Failed to start the async runtime");
    let code = runtime.block_on(run());
    // Dropping a runtime waits for its blocking tasks without limit. Shutting
    // down with a timeout drops whatever is left instead, which also kills any
    // worker child still attached to an abandoned request.
    runtime.shutdown_timeout(std::time::Duration::from_secs(1));
    code
}

async fn run() -> std::process::ExitCode {
    // stderr, because stdout carries the output: JSON for every command, and
    // the JSON-RPC stream itself for `mcp` over stdio.
    tracing_subscriber::fmt()
        .with_writer(io::stderr)
        // Colour only for a person reading a terminal; MCP hosts write stderr
        // to log files.
        .with_ansi(io::IsTerminal::is_terminal(&io::stderr()))
        .with_env_filter(EnvFilter::from_default_env())
        .with_target(false)
        .init();

    let cli = Cli::parse();

    let result = match cli.command {
        Commands::Auth { token } => {
            let resolved = match token {
                Some(t) => Ok(t),
                None => commands::read_token_from_stdin(),
            };
            match resolved {
                Ok(t) => commands::auth(&t).await,
                Err(e) => Err(e),
            }
        }

        Commands::List(cmd) => match cmd {
            ListCommands::Mailboxes => commands::list_mailboxes().await,
            ListCommands::Emails { mailbox, limit } => commands::list_emails(&mailbox, limit).await,
            ListCommands::Identities => commands::list_identities().await,
        },

        Commands::Get { email_id } => commands::get_email(&email_id).await,

        Commands::Thread { email_id } => commands::get_thread(&email_id).await,

        Commands::Watch {
            mailbox,
            full,
            poll,
        } => {
            commands::watch(commands::WatchOptions {
                mailbox,
                full,
                poll,
            })
            .await
        }

        Commands::Search {
            text,
            from,
            to,
            cc,
            bcc,
            subject,
            body,
            mailbox,
            has_attachment,
            min_size,
            max_size,
            before,
            after,
            unread,
            flagged,
            limit,
        } => {
            commands::search(
                commands::SearchFilter {
                    text,
                    from,
                    to,
                    cc,
                    bcc,
                    subject,
                    body,
                    mailbox,
                    has_attachment,
                    min_size,
                    max_size,
                    before,
                    after,
                    unread,
                    flagged,
                },
                limit,
            )
            .await
        }

        Commands::Send {
            to,
            subject,
            body,
            cc,
            bcc,
            reply_to,
            from,
            draft,
            html_body,
            html_file,
            attachments,
        } => {
            async {
                let params = build_compose_params(
                    cc.as_deref(),
                    bcc.as_deref(),
                    from.as_deref(),
                    draft,
                    html_body,
                    html_file,
                    &attachments,
                )?;
                commands::send(&to, &subject, &body, reply_to.as_deref(), params).await
            }
            .await
        }

        Commands::Move { email_id, to } => commands::move_email(&email_id, &to).await,

        Commands::Spam { email_id, yes } => {
            if !yes {
                eprintln!("Mark email {} as spam? Use -y to confirm.", email_id);
                std::process::exit(1);
            }
            commands::mark_spam(&email_id).await
        }

        Commands::NotSpam { email_id } => commands::mark_not_spam(&email_id).await,

        Commands::Lists { limit, after } => commands::mailing_lists(limit, after.as_deref()).await,

        Commands::Unsubscribe { email_id, yes } => commands::unsubscribe(&email_id, yes).await,

        Commands::MarkRead { email_id, unread } => commands::mark_read(&email_id, !unread).await,

        Commands::Download {
            email_id,
            output,
            format,
            max_size,
        } => {
            commands::download_attachment(
                &email_id,
                output.as_deref(),
                format.as_deref(),
                max_size.as_deref(),
            )
            .await
        }

        Commands::Reply {
            email_id,
            body,
            all,
            cc,
            bcc,
            from,
            draft,
            html_body,
            html_file,
            attachments,
        } => {
            async {
                let params = build_compose_params(
                    cc.as_deref(),
                    bcc.as_deref(),
                    from.as_deref(),
                    draft,
                    html_body,
                    html_file,
                    &attachments,
                )?;
                commands::reply(&email_id, &body, all, params).await
            }
            .await
        }

        Commands::Forward {
            email_id,
            to,
            body,
            cc,
            bcc,
            from,
            draft,
            html_body,
            html_file,
            attachments,
        } => {
            async {
                let params = build_compose_params(
                    cc.as_deref(),
                    bcc.as_deref(),
                    from.as_deref(),
                    draft,
                    html_body,
                    html_file,
                    &attachments,
                )?;
                commands::forward(&email_id, &to, &body, params).await
            }
            .await
        }

        Commands::Completions { shell } => {
            generate(shell, &mut Cli::command(), "fastmail", &mut io::stdout());
            return std::process::ExitCode::SUCCESS;
        }

        Commands::Masked(cmd) => match cmd {
            MaskedCommands::List => commands::list_masked_emails().await,
            MaskedCommands::Create {
                domain,
                description,
                prefix,
            } => {
                commands::create_masked_email(
                    domain.as_deref(),
                    description.as_deref(),
                    prefix.as_deref(),
                )
                .await
            }
            MaskedCommands::Enable { id } => commands::enable_masked_email(&id).await,
            MaskedCommands::Disable { id } => commands::disable_masked_email(&id).await,
            MaskedCommands::Delete { id, yes } => {
                if !yes {
                    eprintln!("Delete masked email {}? Use -y to confirm.", id);
                    std::process::exit(1);
                }
                commands::delete_masked_email(&id).await
            }
        },

        Commands::Contacts(cmd) => match cmd {
            ContactsCommands::List => commands::list_contacts().await,
            ContactsCommands::Search { query } => commands::search_contacts(&query).await,
            ContactsCommands::Create {
                name,
                email,
                phone,
                organization,
                title,
                notes,
            } => {
                commands::create_contact(
                    &name,
                    email.as_deref(),
                    phone.as_deref(),
                    organization.as_deref(),
                    title.as_deref(),
                    notes.as_deref(),
                )
                .await
            }
            ContactsCommands::Update {
                contact_id,
                name,
                email,
                phone,
                organization,
                title,
                notes,
            } => {
                commands::update_contact(
                    &contact_id,
                    name.as_deref(),
                    email.as_deref(),
                    phone.as_deref(),
                    organization.as_deref(),
                    title.as_deref(),
                    notes.as_deref(),
                )
                .await
            }
            ContactsCommands::Delete { contact_id, yes } => {
                if !yes {
                    eprintln!("Delete contact {}? Use -y to confirm.", contact_id);
                    std::process::exit(1);
                }
                commands::delete_contact(&contact_id).await
            }
        },

        Commands::Mcp {
            http,
            graphql,
            graphiql,
            browser,
            allowed_hosts,
        } => {
            let graphiql = graphiql || browser;
            let surfaces = mcp::HttpSurfaces {
                graphql: graphql || graphiql,
                graphiql,
                browser,
            };
            // Any HTTP-only surface implies the HTTP transport, at its default address.
            let addr = http.or_else(|| (surfaces.graphql).then(|| DEFAULT_HTTP_ADDR.to_string()));
            match addr {
                Some(addr) => mcp::run_http_server(&addr, surfaces, &allowed_hosts).await,
                None => mcp::run_server().await,
            }
        }
    };

    if let Err(e) = result {
        Output::<()>::error(e.to_string()).print();
        std::process::exit(1);
    }
    std::process::ExitCode::SUCCESS
}

/// musl's allocator, which the static Linux builds otherwise use, is slow and
/// serialises threads that allocate at once; glibc's keeps freed memory in
/// per-thread arenas. mimalloc is fast under concurrent load and returns
/// freed memory to the system.
#[global_allocator]
static GLOBAL: mimalloc::MiMalloc = mimalloc::MiMalloc;
