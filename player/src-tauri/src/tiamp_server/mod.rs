use std::net::SocketAddr;
use std::pin::Pin;

use tauri::AppHandle;
use tonic::codegen::tokio_stream::Stream;
use tonic::transport;
use tonic::{Request, Response, Status, transport::Server};

use proto::YtVideoRequest;

use crate::app::{PlayerState, PlayingResource};
use crate::frontend::events::{ChangeVidEvent, SeekEvent, SetPlayingEvent};
use crate::tiamp_server::proto::player_server::{Player, PlayerServer};
use crate::tiamp_server::proto::playing_control::PlayingControlKind;
use crate::tiamp_server::proto::playing_details::PlayingKind;
use crate::tiamp_server::proto::{
    Empty, Playing, PlayingControl, PlayingDetails, PlayingStatus, Timing,
};

pub mod proto {
    tonic::include_proto!("tiamp");
}

#[derive(Debug)]
pub struct MyPlayer {
    app: AppHandle,
    player_state: PlayerState,
}

impl MyPlayer {
    pub async fn run(self, addr: SocketAddr) -> Result<(), transport::Error> {
        Server::builder()
            .add_service(PlayerServer::new(self))
            .serve(addr)
            .await
    }

    pub fn new(app: AppHandle, player_state: PlayerState) -> Self {
        Self { app, player_state }
    }
}
#[tonic::async_trait]
impl Player for MyPlayer {
    async fn play_yt_video(
        &self,
        request: Request<YtVideoRequest>, // Accept request of type HelloRequest
    ) -> Result<Response<proto::Empty>, Status> {
        // Return an instance of type HelloReply
        println!("Got a request: {:?}", request);

        ChangeVidEvent::Youtube {
            code: request.into_inner().video_id,
        }
        .send(&self.app);

        Ok(Response::new(proto::Empty {}))
    }

    async fn details(
        &self,
        _: tonic::Request<Empty>,
    ) -> std::result::Result<tonic::Response<PlayingDetails>, tonic::Status> {
        Ok(Response::new(PlayingDetails {
            status: Some(PlayingStatus {
                playing: if self.player_state.is_running() {
                    Playing::PsPlay
                } else {
                    Playing::PsPause
                } as i32,
                time_abs: self.player_state.progress_time(),
                time_percent: self.player_state.progress_percent(),
                time_end: self.player_state.total_length(),
            }),
            playing_kind: self.player_state.current_resource().await.map(|r| match r {
                PlayingResource::Yt(s) => PlayingKind::YtId(s),
            }),
            name: "".to_owned(),
        }))
    }

    async fn status(
        &self,
        _: tonic::Request<Empty>,
    ) -> std::result::Result<tonic::Response<PlayingStatus>, tonic::Status> {
        Ok(Response::new(PlayingStatus {
            playing: if self.player_state.is_running() {
                Playing::PsPlay
            } else {
                Playing::PsPause
            } as i32,
            time_abs: self.player_state.progress_time(),
            time_percent: self.player_state.progress_percent(),
            time_end: self.player_state.total_length(),
        }))
    }

    async fn control_video(
        &self,
        request: tonic::Request<PlayingControl>,
    ) -> std::result::Result<tonic::Response<Empty>, tonic::Status> {
        match request.into_inner().playing_control_kind {
            None => (),
            Some(PlayingControlKind::Playing(play)) => {
                println!("->> Got play {play} request");
                const PS_PLAY: i32 = proto::Playing::PsPlay as i32;
                const PS_PAUSE: i32 = proto::Playing::PsPause as i32;
                match play {
                    PS_PLAY => SetPlayingEvent::Play.send(&self.app),
                    PS_PAUSE => SetPlayingEvent::Pause.send(&self.app),
                    _ => (),
                }
            }
            Some(PlayingControlKind::Timing(Timing { time, dir })) => {
                println!("->> Got timing {dir:?} {time:?} request");
                const TD_PERCENT: i32 = proto::TimeDirection::TdPercent as i32;
                const TD_FORWARD: i32 = proto::TimeDirection::TdForward as i32;
                const TD_BACKWARDS: i32 = proto::TimeDirection::TdBackwards as i32;
                const TD_FROM_START: i32 = proto::TimeDirection::TdFromStart as i32;
                const TD_FROM_END: i32 = proto::TimeDirection::TdFromEnd as i32;
                match dir {
                    TD_PERCENT => SeekEvent::Percent(time).send(&self.app),
                    TD_FORWARD => SeekEvent::Forwards(time).send(&self.app),
                    TD_BACKWARDS => SeekEvent::Backwards(time).send(&self.app),
                    TD_FROM_START => SeekEvent::FromStart(time).send(&self.app),
                    TD_FROM_END => SeekEvent::FromEnd(time).send(&self.app),
                    _ => (),
                }
            }
        };
        // SetPlayingEvent::Paused
        // .send(&self.app);

        Ok(Response::new(proto::Empty {}))
    }

    type SubscribeUpdatesStream =
        Pin<Box<dyn Stream<Item = Result<PlayingStatus, Status>> + Send + 'static>>;
    async fn subscribe_updates(
        &self,
        _: tonic::Request<Empty>,
    ) -> std::result::Result<tonic::Response<Self::SubscribeUpdatesStream>, tonic::Status> {
        Ok(Response::new(todo!()))
    }
}
