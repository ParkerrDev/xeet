use anyhow::{Context, Result};
use clap::{Parser, Subcommand};
use colored::*;
use std::env;
use std::fs;
use std::path::PathBuf;
use twitter_v2::{authorization::Oauth1aToken, TwitterApi};

#[derive(Parser)]
#[clap(name = "xeet", about = "Xeet from your terminal", version)]
struct Cli {
    #[clap(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Send a xeet
    Post {
        /// Number of minutes to wait before sending the xeet (optional)
        #[clap(short, long)]
        schedule: Option<u64>,

        /// The text of your xeet
        #[clap(trailing_var_arg = true)]
        text: Vec<String>,
    },
    /// Setup your Twitter credentials
    Setup,
    /// View recent schedule logs
    Logs {
        /// Show full logs (default shows only the latest)
        #[clap(short, long)]
        all: bool,
    },
}

struct Config {
    consumer_key: String,
    consumer_secret: String,
    access_token: String,
    access_secret: String,
}

impl Config {
    fn from_env() -> Result<Self> {
        // Only use global config file
        Self::from_config_file()
    }

    fn from_config_file() -> Result<Self> {
        let config_path = Self::get_config_path()?;

        let config_str = fs::read_to_string(&config_path).context(format!(
            "Failed to read config file at {:?}. Run 'xeet setup' to create it.",
            config_path
        ))?;

        let parsed_config: toml::Value =
            toml::from_str(&config_str).context("Failed to parse config file as TOML")?;

        let creds = parsed_config
            .get("credentials")
            .context("No 'credentials' section in config file")?;

        let consumer_key = creds
            .get("consumer_key")
            .and_then(|v| v.as_str())
            .context("Missing consumer_key in config")?
            .to_string();

        let consumer_secret = creds
            .get("consumer_secret")
            .and_then(|v| v.as_str())
            .context("Missing consumer_secret in config")?
            .to_string();

        let access_token = creds
            .get("access_token")
            .and_then(|v| v.as_str())
            .context("Missing access_token in config")?
            .to_string();

        let access_secret = creds
            .get("access_secret")
            .and_then(|v| v.as_str())
            .context("Missing access_secret in config")?
            .to_string();

        Ok(Config {
            consumer_key,
            consumer_secret,
            access_token,
            access_secret,
        })
    }

    fn get_config_path() -> Result<PathBuf> {
        let home = if cfg!(windows) {
            env::var("APPDATA").context("APPDATA environment variable not set")?
        } else {
            let home = env::var("HOME").context("HOME environment variable not set")?;
            format!("{}/.config", home)
        };

        Ok(PathBuf::from(format!("{}/xeet/config.toml", home)))
    }
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Post { schedule, text } => {
            let text = text.join(" ");
            match schedule {
                Some(minutes) => {
                    schedule_xeet(minutes, text).await?;
                }
                None => {
                    send_xeet(text).await?;
                }
            }
        }
        Commands::Setup => {
            setup()?;
        }
        Commands::Logs { all } => {
            view_logs(all)?;
        }
    }

    Ok(())
}

async fn send_xeet(text: String) -> Result<()> {
    let config = Config::from_env()?;

    let auth = Oauth1aToken::new(
        config.consumer_key,
        config.consumer_secret,
        config.access_token,
        config.access_secret,
    );

    let twitter_client = TwitterApi::new(auth);

    match twitter_client.post_tweet().text(text).send().await {
        Ok(response) => {
            if let Some(ref xeet) = response.data {
                println!("{} {}", "✓".green().bold(), xeet.id);
            } else {
                println!("{}", "✓".green().bold());
            }
            Ok(())
        }
        Err(e) => {
            println!("{} {}", "✗".red().bold(), e);
            anyhow::bail!("Failed to send xeet")
        }
    }
}

fn setup() -> Result<()> {
    let config_path = Config::get_config_path()?;
    let config_dir = config_path.parent().unwrap();

    // Create config directory if it doesn't exist
    if !config_dir.exists() {
        fs::create_dir_all(config_dir).context("Failed to create config directory")?;
    }

    println!("{}", "Setup:".cyan().bold());

    let config_location = if cfg!(windows) {
        "%APPDATA%\\xeet\\config.toml"
    } else {
        "~/.config/xeet/config.toml"
    };

    println!("1. Get API keys @ {}", "developer.x.com".green());
    println!("2. Create TOML @ {}", config_location.yellow());
    println!();
    println!("[credentials]");
    println!("consumer_key = \"your_api_key\"");
    println!("consumer_secret = \"your_api_secret\"");
    println!("access_token = \"your_access_token\"");
    println!("access_secret = \"your_access_token_secret\"");

    Ok(())
}

/// The command that waits and then posts, where there is a POSIX shell.
///
/// The post's text is handed to the shell as an argument and is never part of
/// the line the shell runs. It used to be pasted into that line between
/// double quotes, where a `$`, a backtick or a backslash in a post meant what
/// it means to a shell: a post that mentioned `$(...)` ran it, and one with an
/// apostrophe in it broke the line and was never sent.
fn delayed_post(
    delay_secs: u64,
    program: &std::path::Path,
    text: &str,
    log: &std::path::Path,
) -> std::process::Command {
    let mut cmd = std::process::Command::new("sh");
    cmd.arg("-c")
        .arg(r#"(sleep "$1" && "$2" post "$3" >>"$4" 2>&1) &"#)
        .arg("xeet-schedule")
        .arg(delay_secs.to_string())
        .arg(program)
        .arg(text)
        .arg(log)
        .stdin(std::process::Stdio::null());
    cmd
}

async fn schedule_xeet(minutes: u64, text: String) -> Result<()> {
    println!(
        "{} Scheduling post for {} minutes from now",
        "⏰".cyan().bold(),
        minutes
    );

    // Convert minutes to seconds
    let delay_secs = minutes * 60;

    // Create a command to schedule the post using another process
    let current_exe = env::current_exe().context("Failed to get current executable path")?;

    // Create logs directory inside the config directory
    let config_path = Config::get_config_path()?;
    let logs_dir = config_path.parent().unwrap().join("logs");
    if !logs_dir.exists() {
        fs::create_dir_all(&logs_dir).context("Failed to create logs directory")?;
    }

    // Create a timestamped log file name
    let now = chrono::Local::now();
    let log_file = logs_dir.join(format!("schedule_{}.log", now.format("%Y%m%d_%H%M%S")));

    // Build the command that will be run in the background with output redirected to log file
    let mut command = if cfg!(windows) {
        let mut cmd = std::process::Command::new("cmd");
        cmd.args([
            "/C", 
            &format!(
                "echo Scheduled at: {} > \"{}\" && echo Will execute at: {} >> \"{}\" && echo Command: {} post \"{}\" >> \"{}\" && timeout /T {} /NOBREAK > nul && \"{}\" post \"{}\" 2>> \"{}\" >> \"{}\"",
                now.format("%Y-%m-%d %H:%M:%S"),
                log_file.display(),
                now.checked_add_signed(chrono::Duration::minutes(minutes as i64))
                    .unwrap_or(now)
                    .format("%Y-%m-%d %H:%M:%S"),
                log_file.display(),
                current_exe.display(),
                text.replace("\"", "\\\""),
                log_file.display(),
                delay_secs,
                current_exe.display(),
                text.replace("\"", "\\\""),
                log_file.display(),
                log_file.display()
            )
        ]);
        cmd
    } else {
        // The header is written from here, and the text is handed to the
        // shell as an argument: see `delayed_post`.
        let header = format!(
            "Scheduled at: {}\nWill execute at: {}\nCommand: {} post {:?}\n",
            now.format("%Y-%m-%d %H:%M:%S"),
            now.checked_add_signed(chrono::Duration::minutes(minutes as i64))
                .unwrap_or(now)
                .format("%Y-%m-%d %H:%M:%S"),
            current_exe.display(),
            text,
        );
        fs::write(&log_file, header).context("Failed to write the schedule's log")?;
        delayed_post(delay_secs, &current_exe, &text, &log_file)
    };

    // Spawn the process
    match command.spawn() {
        Ok(_) => {
            let scheduled_time = now
                .checked_add_signed(chrono::Duration::minutes(minutes as i64))
                .map(|dt| dt.format("%H:%M:%S").to_string())
                .unwrap_or_else(|| format!("{} minutes from now", minutes));

            println!(
                "{} Post scheduled successfully for {}. Terminal is free to use.",
                "✓".green().bold(),
                scheduled_time
            );
            println!(
                "{} Check logs at {} if the post fails to send.",
                "📝".cyan().bold(),
                log_file.display()
            );
        }
        Err(e) => {
            println!("{} Failed to schedule post: {}", "✗".red().bold(), e);
            anyhow::bail!("Failed to schedule post");
        }
    }

    Ok(())
}

fn view_logs(all: bool) -> Result<()> {
    let config_path = Config::get_config_path()?;
    let logs_dir = config_path.parent().unwrap().join("logs");

    if !logs_dir.exists() {
        println!("{} No logs found.", "📝".cyan().bold());
        return Ok(());
    }

    let mut log_files = fs::read_dir(&logs_dir)?
        .filter_map(|entry| entry.ok())
        .filter(|entry| entry.file_type().map(|ft| ft.is_file()).unwrap_or(false))
        .filter(|entry| entry.file_name().to_string_lossy().starts_with("schedule_"))
        .map(|entry| entry.path())
        .collect::<Vec<_>>();

    // Sort by file name (which contains timestamp) in reverse order to get newest first
    log_files.sort_by(|a, b| b.file_name().cmp(&a.file_name()));

    if log_files.is_empty() {
        println!("{} No logs found.", "📝".cyan().bold());
        return Ok(());
    }

    if all {
        println!("{} All logs (newest first):", "📝".cyan().bold());
        for log_file in log_files {
            println!(
                "\n{} {}:",
                "📄".yellow().bold(),
                log_file.file_name().unwrap().to_string_lossy()
            );
            match fs::read_to_string(&log_file) {
                Ok(content) => {
                    for line in content.lines() {
                        println!("  {}", line);
                    }
                }
                Err(e) => println!("  Error reading log: {}", e),
            }
            println!("---");
        }
    } else {
        println!("{} Latest log:", "📝".cyan().bold());
        let latest_log = &log_files[0];
        println!(
            "{} {}:",
            "📄".yellow().bold(),
            latest_log.file_name().unwrap().to_string_lossy()
        );
        match fs::read_to_string(latest_log) {
            Ok(content) => {
                for line in content.lines() {
                    println!("  {}", line);
                }
            }
            Err(e) => println!("  Error reading log: {}", e),
        }
    }

    Ok(())
}

#[cfg(all(test, unix))]
mod tests {
    use super::delayed_post;

    #[test]
    fn a_posts_text_is_never_part_of_the_line_the_shell_runs() {
        let text = "It's $(touch /tmp/xeet-should-not-exist) `id` \"quoted\" $HOME \\ done";
        let log = std::env::temp_dir().join(format!("xeet-test-{}.log", std::process::id()));
        let _ = std::fs::remove_file(&log);
        let mut command = delayed_post(0, std::path::Path::new("/bin/echo"), text, &log);
        let line = command
            .get_args()
            .nth(1)
            .map(|script| script.to_string_lossy().into_owned())
            .unwrap_or_default();
        assert!(
            !line.contains("touch") && !line.contains("quoted"),
            "{line}"
        );
        assert!(command.status().expect("sh runs").success());
        // The shell returns at once and the post follows in the background.
        let mut said = String::new();
        for _ in 0..100 {
            said = std::fs::read_to_string(&log).unwrap_or_default();
            if said.ends_with('\n') {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        let _ = std::fs::remove_file(&log);
        assert_eq!(
            said,
            format!("post {text}\n"),
            "the text arrived as it was written"
        );
        assert!(!std::path::Path::new("/tmp/xeet-should-not-exist").exists());
    }
}
