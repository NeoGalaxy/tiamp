use std::net::SocketAddr;

use tauri::AppHandle;
use tonic::transport;
use tonic::{Request, Response, Status, transport::Server};

use proto::YtVideoRequest;
use proto::yt_player_server::{YtPlayer, YtPlayerServer};

use crate::frontend::events::ChangeVidEvent;

pub mod proto {
    tonic::include_proto!("tiamp");
}

#[derive(Debug)]
pub struct Player {
    app: AppHandle,
}

impl Player {
    pub async fn run(self, addr: SocketAddr) -> Result<(), transport::Error> {
        Server::builder()
            .add_service(YtPlayerServer::new(self))
            .serve(addr)
            .await
    }

    pub fn new(app: AppHandle) -> Self {
        Self { app }
    }
}
#[tonic::async_trait]
impl YtPlayer for Player {
    async fn play_video(
        &self,
        request: Request<YtVideoRequest>, // Accept request of type HelloRequest
    ) -> Result<Response<proto::Empty>, Status> {
        // Return an instance of type HelloReply
        println!("Got a request: {:?}", request);

        ChangeVidEvent::Youtube {
            code: request.into_inner().video_id,
        }
        .send(&self.app);

        Ok(Response::new(proto::Empty {})) // Send back our formatted greeting
    }
}
