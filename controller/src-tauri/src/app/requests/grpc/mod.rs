use serde::Serialize;
use specta::Type;
use tokio::sync::Mutex;
use tonic::transport;

use crate::app::requests::grpc::proto::{
    Empty, Playing, TimeDirection, Timing, VideoControl, YtVideoRequest,
    player_client::PlayerClient, video_control::Kind,
};

mod proto {
    tonic::include_proto!("tiamp");
}

#[derive(Clone, PartialEq, Serialize, Type)]
pub struct VideoDetails {
    pub status: VideoStatus,
    pub yt_id: String,
}
#[derive(Clone, Copy, PartialEq, Serialize, Type)]
pub struct VideoStatus {
    pub time: f64,
    pub playing: i32,
}

impl From<proto::VideoStatus> for VideoStatus {
    fn from(value: proto::VideoStatus) -> Self {
        Self {
            time: value.time,
            playing: value.playing,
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

pub async fn run_cmd<'a, T, R>(
    client: &'a mut Option<PlayerClient<transport::Channel>>,
    addr: &'static str,
    mut cmd: impl FnMut(&'a mut PlayerClient<transport::Channel>) -> R,
) -> Result<tonic::Response<T>, TiampConnectionError>
where
    R: 'a + Future<Output = Result<tonic::Response<T>, tonic::Status>>,
{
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
    let client = client.as_mut().unwrap();

    cmd(client).await.map_err(|e| match e.code() {
        tonic::Code::Cancelled
        | tonic::Code::DeadlineExceeded
        | tonic::Code::NotFound
        | tonic::Code::Aborted
        | tonic::Code::Unavailable => TiampConnectionError::NoServer,
        _ => {
            log::error!("Can't play video: {}", e);
            TiampConnectionError::Other {
                err: e.to_string(),
                details: format!("{e:?}"),
            }
        }
    })
}
impl TiampClient {
    pub async fn new(addr: &'static str) -> Self {
        Self {
            addr,
            inner: None.into(),
        }
    }
    pub async fn play_yt_video(&self, id: String) -> Result<(), TiampConnectionError> {
        let mut client = self.inner.lock().await;
        run_cmd(&mut *client, self.addr, |c| {
            c.play_yt_video(tonic::Request::new(YtVideoRequest {
                video_id: id.to_owned(),
            }))
        })
        .await
        .map(|_| ())
    }
    pub async fn get_details(&self) -> Result<VideoDetails, TiampConnectionError> {
        let mut client = self.inner.lock().await;
        run_cmd(&mut *client, self.addr, |c| {
            c.details(tonic::Request::new(Empty {}))
        })
        .await
        .map(|v| v.into_inner())
        .map(|v| VideoDetails {
            status: v.status.unwrap().into(),
            yt_id: v.yt_id,
        })
    }
    pub async fn get_status(&self) -> Result<VideoStatus, TiampConnectionError> {
        let mut client = self.inner.lock().await;
        run_cmd(&mut *client, self.addr, |c| {
            c.status(tonic::Request::new(Empty {}))
        })
        .await
        .map(|v| v.into_inner().into())
    }
    pub async fn set_play(&self) -> Result<(), TiampConnectionError> {
        let mut client = self.inner.lock().await;
        run_cmd(&mut *client, self.addr, |c| {
            c.control_video(tonic::Request::new(VideoControl {
                kind: Some(Kind::Playing(Playing::PsPlay as i32)),
            }))
        })
        .await
        .map(|_| ())
    }
    pub async fn set_pause(&self) -> Result<(), TiampConnectionError> {
        let mut client = self.inner.lock().await;
        run_cmd(&mut *client, self.addr, |c| {
            c.control_video(tonic::Request::new(VideoControl {
                kind: Some(Kind::Playing(Playing::PsPause as i32)),
            }))
        })
        .await
        .map(|_| ())
    }
    pub async fn seek(&self, pos: f64) -> Result<(), TiampConnectionError> {
        let mut client = self.inner.lock().await;
        run_cmd(&mut *client, self.addr, |c| {
            c.control_video(tonic::Request::new(VideoControl {
                kind: Some(Kind::Timing(Timing {
                    time: pos,
                    dir: TimeDirection::TdPercent as i32,
                })),
            }))
        })
        .await
        .map(|_| ())
    }
    pub async fn connect_updates(&self) -> Result<(), TiampConnectionError> {
        let mut client = self.inner.lock().await;
        run_cmd(&mut *client, self.addr, |c| {
            c.subscribe_updates(tonic::Request::new(Empty {}))
        })
        .await
        .map(|_| ())
    }
}
