use anyhow::Result;
use caustic_common::ipc::{default_socket_path, IpcCodec, IpcFrame, IpcRequest, IpcResponse};
use caustic_common::{LayoutMode, VrrMode};
use clap::{Parser, Subcommand};
use std::os::unix::net::UnixStream;

#[derive(Parser)]
#[command(name = "causticctl", about = "CLI-управление композитором Caustic DE")]
struct Cli {
    #[arg(long, default_value_t = false)]
    json: bool,

    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    Status,
    Workspace {
        id: u8,
    },
    Layout {
        mode: String,
    },
    Keymap {
        layout: String,
    },
    Output {
        name: String,
        #[arg(long)]
        scale: Option<f64>,
        #[arg(long)]
        vrr: Option<String>,
    },
    Screenshot {
        #[arg(long)]
        stream: bool,
    },
    Lock,
    Reload,
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    let req = match cli.command {
        Commands::Status => IpcRequest::GetState,
        Commands::Workspace { id } => IpcRequest::SwitchWorkspace(id),
        Commands::Layout { mode } => {
            let parsed = if mode == "floating" {
                LayoutMode::Floating
            } else {
                LayoutMode::Tiling
            };
            IpcRequest::SetLayout(parsed)
        }
        Commands::Keymap { layout } => IpcRequest::SetXkbLayout(layout),
        Commands::Output { name, scale, vrr } => IpcRequest::SetOutputConfig {
            name,
            scale,
            vrr: vrr.map(|v| match v.as_str() {
                "on" => VrrMode::On,
                "off" => VrrMode::Off,
                _ => VrrMode::OnDemand,
            }),
        },
        Commands::Screenshot { stream } => IpcRequest::CaptureScreenshot {
            region: None,
            pipewire_stream: stream,
        },
        Commands::Lock => IpcRequest::LockSession,
        Commands::Reload => IpcRequest::ReloadConfig,
    };

    let codec = if cli.json {
        IpcCodec::Json
    } else {
        IpcCodec::Bincode
    };
    let mut stream = UnixStream::connect(default_socket_path())?;
    IpcFrame::write_message(&mut stream, &req, codec)?;
    let resp: IpcResponse = IpcFrame::read_message(&mut stream)?;

    println!("{}", serde_json::to_string_pretty(&resp)?);
    Ok(())
}
