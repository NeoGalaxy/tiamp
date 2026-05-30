use std::{collections::HashMap, sync::Arc};

use serde::Serialize;
use specta::Type;
use tokio::sync::{Mutex, RwLock};
use tonic::transport;

use crate::app::communication::tiamc::proto::{
    Empty, Playing, PlayingControl, TimeDirection, Timing, YtVideoRequest,
    player_client::PlayerClient, playing_control::PlayingControlKind,
};

mod proto {
    tonic::include_proto!("tiamp");
}

#[derive(Clone, PartialEq, Serialize, Type)]
pub struct VideoDetails {
    pub status: PlayingStatus,
    pub yt_id: Option<String>,
}
#[derive(Clone, Copy, PartialEq, Serialize, Type)]
pub struct PlayingStatus {
    pub time_abs: f64,
    pub time_percent: f64,
    pub time_end: f64,
    pub playing: bool,
}

impl From<proto::PlayingStatus> for PlayingStatus {
    fn from(value: proto::PlayingStatus) -> Self {
        Self {
            time_abs: value.time_abs,
            time_percent: value.time_percent,
            time_end: value.time_end,
            playing: value.playing == proto::Playing::PsPlay as i32,
        }
    }
}

#[derive(Type, Serialize, Debug)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum TiampConnectionError {
    NoServer,
    Other { err: String, details: String },
}

#[derive(Debug, Clone, Type, Serialize)]
pub struct PlayerAddr {
    id: String,
    name: String,
    ips: Vec<std::net::IpAddr>,
    port: u16,
    selected: bool,
}

pub struct TiampClient {
    client: Mutex<Option<PlayerClient<transport::Channel>>>,
    players: Arc<RwLock<HashMap<String, PlayerAddr>>>,
    selected: Arc<RwLock<Option<PlayerAddr>>>,
    _mdns: mdns_sd::ServiceDaemon,
}

pub async fn check_connection<'a>(
    client: &'a mut Option<PlayerClient<transport::Channel>>,
    selected: &RwLock<Option<PlayerAddr>>,
) -> Result<&'a mut PlayerClient<transport::Channel>, TiampConnectionError> {
    // TODO: this code is kinda hidious but it's ok
    if client.is_none() {
        if let Some(selected) = &*selected.read().await {
            log::debug!("No client :/ making a new one");
            for addr in &selected.ips {
                let addr_str = format!("http://{}:{}", addr, &selected.port);
                log::debug!("Testing addr {addr_str:?}....");
                let tmp = PlayerClient::connect(addr_str).await;
                log::debug!("Done....");
                match tmp {
                    Ok(c) => {
                        log::debug!("Found! saving");
                        *client = Some(c);
                        return Ok(client.as_mut().unwrap());
                    }
                    Err(e) => {
                        log::debug!("Didn't work: {e}");
                        // log::error!("Can't connect to serv: {:?}", e);
                        // return Err(TiampConnectionError::NoServer);
                    }
                }
            }
        }
        return Err(TiampConnectionError::NoServer);
    }
    return Ok(client.as_mut().unwrap());
}

pub fn read_err(
    client: &mut Option<PlayerClient<transport::Channel>>,
    e: tonic::Status,
) -> TiampConnectionError {
    match e.code() {
        tonic::Code::Unavailable => {
            *client = None;
            TiampConnectionError::NoServer
        }
        _ => {
            log::error!("Can't play video: {}", e);
            TiampConnectionError::Other {
                details: format!("{e:?}"),
                err: e.to_string(),
            }
        }
    }
}

impl TiampClient {
    pub async fn new() -> Self {
        let (mdns, players, selected) = discovery::start();
        Self {
            client: None.into(),
            players,
            _mdns: mdns,
            selected,
        }
    }
    pub async fn play_yt_video(&self, id: String) -> Result<(), TiampConnectionError> {
        let mut client_opt = self.client.lock().await;
        let client = check_connection(&mut client_opt, &self.selected).await?;
        client
            .play_yt_video(tonic::Request::new(YtVideoRequest {
                video_id: id.to_owned(),
            }))
            .await
            .map_err(|e| read_err(&mut client_opt, e))
            .map(|_| ())
    }
    pub async fn is_connected(&self) -> Result<bool, TiampConnectionError> {
        let mut client_opt = self.client.lock().await;
        Ok(check_connection(&mut client_opt, &self.selected)
            .await
            .is_ok())
    }
    pub async fn players(&self) -> Result<Vec<PlayerAddr>, TiampConnectionError> {
        let players = self.players.read().await;
        let selected = self.selected.read().await;
        Ok(players
            .values()
            .cloned()
            .map(|x| {
                if Some(&x.id) == selected.as_ref().map(|s| &s.id) {
                    PlayerAddr {
                        selected: true,
                        ..x
                    }
                } else {
                    x
                }
            })
            .collect())
    }
    pub async fn select_player(&self, id: Option<String>) -> Result<bool, TiampConnectionError> {
        let new_player = if let Some(id) = id {
            let players = self.players.read().await;
            let Some(new_player) = players.get(&id).cloned() else {
                return Ok(false);
            };
            Some(new_player)
        } else {
            None
        };
        let mut client = self.client.lock().await;
        let mut selected = self.selected.write().await;
        *client = None;
        *selected = new_player;
        Ok(true)
    }
    pub async fn get_details(&self) -> Result<VideoDetails, TiampConnectionError> {
        let mut client_opt = self.client.lock().await;
        let client = check_connection(&mut client_opt, &self.selected).await?;
        client
            .details(tonic::Request::new(Empty {}))
            .await
            .map_err(|e| read_err(&mut client_opt, e))
            .map(|v| v.into_inner())
            .and_then(|v| {
                Ok(VideoDetails {
                    status: v.status.unwrap().into(),
                    yt_id: match v.playing_kind {
                        Some(proto::playing_details::PlayingKind::YtId(vid)) => Some(vid),
                        None => None,
                    },
                })
            })
    }
    pub async fn get_status(&self) -> Result<PlayingStatus, TiampConnectionError> {
        let mut client_opt = self.client.lock().await;
        let client = check_connection(&mut client_opt, &self.selected).await?;
        client
            .status(tonic::Request::new(Empty {}))
            .await
            .map_err(|e| read_err(&mut client_opt, e))
            .map(|v| v.into_inner().into())
    }
    pub async fn set_play(&self) -> Result<(), TiampConnectionError> {
        let mut client_opt = self.client.lock().await;
        let client = check_connection(&mut client_opt, &self.selected).await?;
        log::debug!("Send play to player");
        client
            .control_video(tonic::Request::new(PlayingControl {
                playing_control_kind: Some(PlayingControlKind::Playing(Playing::PsPlay as i32)),
            }))
            .await
            .map_err(|e| read_err(&mut client_opt, e))
            .map(|_| ())
    }
    pub async fn set_pause(&self) -> Result<(), TiampConnectionError> {
        let mut client_opt = self.client.lock().await;
        let client = check_connection(&mut client_opt, &self.selected).await?;
        log::debug!("Send pause to player");
        client
            .control_video(tonic::Request::new(PlayingControl {
                playing_control_kind: Some(PlayingControlKind::Playing(Playing::PsPause as i32)),
            }))
            .await
            .map_err(|e| read_err(&mut client_opt, e))
            .map(|_| ())
    }
    pub async fn seek_percent(&self, pos: f64) -> Result<(), TiampConnectionError> {
        let mut client_opt = self.client.lock().await;
        let client = check_connection(&mut client_opt, &self.selected).await?;
        log::debug!("Send seek {pos}% to player");
        client
            .control_video(tonic::Request::new(PlayingControl {
                playing_control_kind: Some(PlayingControlKind::Timing(Timing {
                    time: pos,
                    dir: TimeDirection::TdPercent as i32,
                })),
            }))
            .await
            .map_err(|e| read_err(&mut client_opt, e))
            .map(|_| ())
    }
    pub async fn seek_relative(&self, val: f64) -> Result<(), TiampConnectionError> {
        let mut client_opt = self.client.lock().await;
        let client = check_connection(&mut client_opt, &self.selected).await?;
        log::debug!("Send seek relative {val} to player");
        client
            .control_video(tonic::Request::new(PlayingControl {
                playing_control_kind: Some(PlayingControlKind::Timing(Timing {
                    time: val.abs(),
                    dir: if val > 0.0 {
                        TimeDirection::TdForward as i32
                    } else {
                        TimeDirection::TdBackwards as i32
                    },
                })),
            }))
            .await
            .map_err(|e| read_err(&mut client_opt, e))
            .map(|_| ())
    }
    pub async fn connect_updates(&self) -> Result<(), TiampConnectionError> {
        let mut client_opt = self.client.lock().await;
        let client = check_connection(&mut client_opt, &self.selected).await?;
        client
            .subscribe_updates(tonic::Request::new(Empty {}))
            .await
            .map_err(|e| read_err(&mut client_opt, e))
            .map(|_| ())
    }
}

pub mod discovery {
    use std::{collections::HashMap, sync::Arc};

    use mdns_sd::{ServiceDaemon, ServiceEvent};
    use tauri::async_runtime::spawn;
    use tokio::sync::RwLock;

    use crate::app::communication::tiamc::PlayerAddr;

    pub fn start() -> (
        ServiceDaemon,
        Arc<RwLock<HashMap<String, super::PlayerAddr>>>,
        Arc<RwLock<Option<super::PlayerAddr>>>,
    ) {
        // Create a daemon
        let mdns = ServiceDaemon::new().expect("Failed to create daemon");

        // Browse for a service type.
        let service_type = "_tiam-player._udp.local.";
        let receiver = mdns.browse(service_type).expect("Failed to browse");

        let player_list = Arc::new(RwLock::new(HashMap::new()));
        let selected = Arc::new(RwLock::new(None));

        spawn({
            let player_list = player_list.clone();
            let selected = selected.clone();

            async move {
                loop {
                    let event = match receiver.recv_async().await {
                        Ok(e) => e,
                        Err(_) /* Disconnected */ => break,
                    };
                    match event {
                        ServiceEvent::ServiceResolved(serv) => {
                            log::info!("Saw server: {serv:?}");
                            let ips = serv.addresses.iter().map(|a| a.to_ip_addr()).collect();
                            log::info!(
                                "name: {}, port: {}, addrs: {:?}",
                                serv.fullname,
                                serv.port,
                                ips
                            );
                            let mut list = player_list.write().await;
                            let player = PlayerAddr {
                                id: serv.fullname.to_owned(),
                                name: serv.host.to_owned(),
                                ips,
                                port: serv.port,
                                selected: false,
                            };
                            if list.is_empty() {
                                *selected.write().await = Some(player.clone());
                            }
                            list.insert(serv.fullname.to_owned(), player);
                        }

                        ServiceEvent::ServiceRemoved(_ty, name) => {
                            player_list.write().await.remove(&name);
                            {
                                let mut selected = selected.write().await;
                                if let Some(s) = &*selected
                                    && s.id == name
                                {
                                    *selected = None;
                                }
                            }
                        }

                        evt => log::info!("got other DNS event: {evt:?}"),
                    }
                }
            }
        });

        (mdns, player_list, selected)
    }
}
