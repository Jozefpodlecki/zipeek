use crate::error::Result;
use clap::Subcommand;
use std::{env, io, net::SocketAddrV4, path::PathBuf};
use zipeek_native::gateway::{self, DeviceId, SpeechGateway};

#[derive(Debug, Subcommand)]
pub enum GatewayCommand {
    Serve {
        #[arg(long)]
        address: SocketAddrV4,
        #[arg(long)]
        root: Option<PathBuf>,
        #[arg(long)]
        pair_directory: Option<PathBuf>,
    },
    Devices {
        #[arg(long)]
        root: Option<PathBuf>,
    },
    Revoke {
        device: String,
        #[arg(long)]
        root: Option<PathBuf>,
    },
}

fn storage(root: Option<PathBuf>) -> Result<PathBuf> {
    let root = root
        .or_else(|| {
            #[cfg(windows)]
            {
                env::var_os("LOCALAPPDATA")
                    .map(PathBuf::from)
                    .map(|path| path.join("zipeek/lan-gateway"))
            }
            #[cfg(not(windows))]
            {
                env::var_os("XDG_DATA_HOME")
                    .map(PathBuf::from)
                    .or_else(|| {
                        env::var_os("HOME")
                            .map(PathBuf::from)
                            .map(|path| path.join(".local/share"))
                    })
                    .map(|path| path.join("zipeek/lan-gateway"))
            }
        })
        .ok_or("Cannot locate private gateway storage")?;
    if !root.is_absolute() {
        return Err("Gateway storage must be absolute".into());
    }
    Ok(root)
}

pub async fn run(command: GatewayCommand) -> Result<()> {
    match command {
        GatewayCommand::Serve {
            address,
            root,
            pair_directory,
        } => {
            let server = SpeechGateway::start(storage(root)?, address)
                .await
                .map_err(io::Error::other)?;
            if let Some(directory) = pair_directory {
                let paired = server
                    .pair_device(directory)
                    .await
                    .map_err(io::Error::other)?;
                println!("Pairing document: {}", paired.path.display());
                println!("Paired device ID: {}", paired.device);
            }
            println!("Authenticated speech gateway: https://{}", server.address());
            tokio::signal::ctrl_c().await?;
            server.shutdown().await.map_err(io::Error::other)?;
        }
        GatewayCommand::Devices { root } => {
            let root = storage(root)?;
            let devices = tokio::task::spawn_blocking(move || gateway::devices(&root))
                .await?
                .map_err(io::Error::other)?;
            for device in devices {
                println!("{device}");
            }
        }
        GatewayCommand::Revoke { device, root } => {
            let device = DeviceId::parse(&device).ok_or("Invalid gateway device ID")?;
            let root = storage(root)?;
            let removed = tokio::task::spawn_blocking(move || gateway::revoke(&root, device))
                .await?
                .map_err(io::Error::other)?;
            println!("Gateway credential revoked: {removed}");
        }
    }
    Ok(())
}
