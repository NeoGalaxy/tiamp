use tokio::sync::Mutex;
use tonic::transport;

use crate::app::requests::grpc::proto::YtVideoRequest;

pub mod proto {
    tonic::include_proto!("tiamp");
}

#[derive(Debug)]
pub struct TiampClient {
    inner: Mutex<proto::yt_player_client::YtPlayerClient<transport::Channel>>,
}

impl TiampClient {
    pub async fn new(addr: &'static str) -> Self {
        Self {
            inner: proto::yt_player_client::YtPlayerClient::connect(addr)
                .await
                .unwrap()
                .into(),
        }
    }

    pub async fn play_yt_video(&self, id: String) -> Result<(), String> {
        let request = tonic::Request::new(YtVideoRequest { video_id: id });
        self.inner
            .lock()
            .await
            .play_video(request)
            .await
            .map(|_| ())
            .map_err(|e| e.to_string())
    }
}
