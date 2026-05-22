use serde::Serialize;
use specta::Type;
use tokio::sync::Mutex;
use tonic::transport;

use crate::app::requests::grpc::proto::{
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

#[derive(Debug)]
pub struct TiampClient {
    addr: &'static str,
    inner: Mutex<Option<PlayerClient<transport::Channel>>>,
}

pub async fn check_connection<'a>(
    client: &'a mut Option<PlayerClient<transport::Channel>>,
    addr: &'static str,
) -> Result<&'a mut PlayerClient<transport::Channel>, TiampConnectionError> {
    if client.is_none() {
        log::info!("connecting to server....");
        match PlayerClient::connect(addr).await {
            Ok(c) => *client = Some(c),
            Err(e) => {
                log::error!("Can't connect to serv: {:?}", e);
                return Err(TiampConnectionError::NoServer);
            }
        }
    };
    Ok(client.as_mut().unwrap())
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
    pub async fn new(addr: &'static str) -> Self {
        Self {
            addr,
            inner: None.into(),
        }
    }
    pub async fn play_yt_video(&self, id: String) -> Result<(), TiampConnectionError> {
        let mut client_opt = self.inner.lock().await;
        let client = check_connection(&mut client_opt, self.addr).await?;
        client
            .play_yt_video(tonic::Request::new(YtVideoRequest {
                video_id: id.to_owned(),
            }))
            .await
            .map_err(|e| read_err(&mut client_opt, e))
            .map(|_| ())
    }
    pub async fn is_connected(&self) -> Result<bool, TiampConnectionError> {
        let mut client_opt = self.inner.lock().await;
        Ok(check_connection(&mut client_opt, self.addr).await.is_ok())
    }
    pub async fn get_details(&self) -> Result<VideoDetails, TiampConnectionError> {
        let mut client_opt = self.inner.lock().await;
        let client = check_connection(&mut client_opt, self.addr).await?;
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
        let mut client_opt = self.inner.lock().await;
        let client = check_connection(&mut client_opt, self.addr).await?;
        client
            .status(tonic::Request::new(Empty {}))
            .await
            .map_err(|e| read_err(&mut client_opt, e))
            .map(|v| v.into_inner().into())
    }
    pub async fn set_play(&self) -> Result<(), TiampConnectionError> {
        let mut client_opt = self.inner.lock().await;
        let client = check_connection(&mut client_opt, self.addr).await?;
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
        let mut client_opt = self.inner.lock().await;
        let client = check_connection(&mut client_opt, self.addr).await?;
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
        let mut client_opt = self.inner.lock().await;
        let client = check_connection(&mut client_opt, self.addr).await?;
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
    pub async fn connect_updates(&self) -> Result<(), TiampConnectionError> {
        let mut client_opt = self.inner.lock().await;
        let client = check_connection(&mut client_opt, self.addr).await?;
        client
            .subscribe_updates(tonic::Request::new(Empty {}))
            .await
            .map_err(|e| read_err(&mut client_opt, e))
            .map(|_| ())
    }
}
