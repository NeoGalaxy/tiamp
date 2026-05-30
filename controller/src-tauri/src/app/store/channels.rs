use std::{
    borrow::Borrow,
    collections::{HashMap, hash_map},
    hash::Hash,
};

use serde::Serialize;
use specta::Type;
use tokio::sync::Mutex;

use crate::app::{
    communication::{
        ReqClient,
        yt::{
            channels::{ChannelRes, ChannelStatisticsRes},
            subscriptions::{DetailedSubRes, GetSubsOrder, SimpleSubRes},
        },
    },
    login::LoginState,
};

pub struct SubsAndChans {
    list: Vec<YtSubId>,
    subs: HashMap<YtSubId, YtChanId>,
    all_chans: HashMap<YtChanId, YtChan>,
    next_token: Option<String>,
    nb_subs: Option<usize>,
    etag: Option<String>,
}

#[derive(Debug, Type, Serialize, Clone)]
pub struct Video {
    id: String,
    thumbnail: Option<String>,
    title: String,
    description: String,
}

impl Video {
    pub fn dummy() -> Self {
        Video {
            id: "".to_owned(),
            thumbnail: Some("#".to_owned()),
            title: "<Load error>".to_owned(),
            description: "...".to_owned(),
        }
    }
}

pub struct YtChanVids {
    next_token: Option<String>,
    vids: Vec<VideoId>,
    nb_vids: Option<usize>,
    etag: Option<String>,
}

pub struct ChannelsStore {
    login: LoginState,
    client: ReqClient,
    subs_chans: Mutex<SubsAndChans>,
    chans_vids: Mutex<HashMap<YtPlaylistId, YtChanVids>>,
    vids_details: Mutex<HashMap<VideoId, Video>>,
}

#[derive(Debug, Clone, Hash, PartialEq, Eq)]
pub struct YtSubId(String);

impl Borrow<String> for YtSubId {
    fn borrow(&self) -> &String {
        &self.0
    }
}

#[derive(Debug, Clone, Hash, PartialEq, Eq)]
pub struct YtChanId(String);

impl Borrow<String> for YtChanId {
    fn borrow(&self) -> &String {
        &self.0
    }
}
impl Borrow<str> for YtChanId {
    fn borrow(&self) -> &str {
        &self.0
    }
}
#[derive(Debug, Clone, Hash, PartialEq, Eq)]
pub struct YtPlaylistId(String);
impl Borrow<String> for YtPlaylistId {
    fn borrow(&self) -> &String {
        &self.0
    }
}
impl Borrow<str> for YtPlaylistId {
    fn borrow(&self) -> &str {
        &self.0
    }
}
#[derive(Debug, Clone, Hash, PartialEq, Eq)]
pub struct VideoId(String);
impl Borrow<String> for VideoId {
    fn borrow(&self) -> &String {
        &self.0
    }
}
impl Borrow<str> for VideoId {
    fn borrow(&self) -> &str {
        &self.0
    }
}

#[derive(Type, Serialize, Clone)]
pub struct YtChan {
    title: String,
    description: String,
    chan_id: String,
    thumbnail: String,
    details: Option<YtChanDetails>,
}

#[derive(Type, Serialize, Clone)]
pub struct YtChanDetails {
    banner: Option<String>,
    url_tag: Option<String>,
    stats: Option<ChannelStatisticsRes>,
    uploads_playlist: String,
    topics: Vec<String>,
}

impl YtChan {
    pub fn dummy() -> Self {
        Self {
            title: "...".into(),
            description: "Loading error".into(),
            chan_id: "".into(),
            thumbnail: "".into(),
            details: None,
        }
    }
}

fn continue_list(list: &mut Vec<YtSubId>, call_res: Vec<SimpleSubRes>) {
    list.extend(call_res.into_iter().map(|subres| YtSubId(subres.id)));
}

fn update_subs(buffer: &mut HashMap<YtSubId, YtChanId>, call_res: &[DetailedSubRes]) {
    for res in call_res {
        buffer.insert(
            YtSubId(res.id.clone()),
            YtChanId(res.snippet.resource_id.channel_id.clone()),
        );
    }
}

fn update_chans(buffer: &mut HashMap<YtChanId, YtChan>, call_res: Vec<DetailedSubRes>) {
    for res in call_res {
        let thumbnail = (res.snippet.thumbnails.medium)
            .or(res.snippet.thumbnails.default)
            .or(res.snippet.thumbnails.high)
            .map(|t| t.url)
            .unwrap_or("".to_string());
        match buffer.entry(YtChanId(res.snippet.resource_id.channel_id.clone())) {
            hash_map::Entry::Occupied(mut occupied_entry) => {
                let entry = occupied_entry.get_mut();
                entry.title = res.snippet.title;
                entry.description = res.snippet.description;
                entry.chan_id = res.snippet.resource_id.channel_id;
                entry.thumbnail = thumbnail;
                entry.details = None;
            }
            hash_map::Entry::Vacant(vacant_entry) => {
                vacant_entry.insert(YtChan {
                    title: res.snippet.title,
                    description: res.snippet.description,
                    chan_id: res.snippet.resource_id.channel_id,
                    thumbnail,
                    details: None,
                });
            }
        }
    }
}

fn update_chans_details(buffer: &mut HashMap<YtChanId, YtChan>, call_res: Vec<ChannelRes>) {
    for res in call_res {
        let thumbnail = (res.snippet.thumbnails.medium)
            .or(res.snippet.thumbnails.default)
            .or(res.snippet.thumbnails.high)
            .map(|t| t.url)
            .unwrap_or("".to_string());
        let details = YtChanDetails {
            banner: res
                .branding_settings
                .image
                .and_then(|i| i.banner_external_url),
            url_tag: res.snippet.custom_url,
            stats: Some(res.statistics),
            uploads_playlist: res.content_details.related_playlists.uploads,
            topics: res.topic_details.topic_categories,
        };
        match buffer.entry(YtChanId(res.id.clone())) {
            hash_map::Entry::Occupied(mut occupied_entry) => {
                let entry = occupied_entry.get_mut();
                entry.title = res.snippet.title;
                entry.description = res.snippet.description;
                entry.chan_id = res.id;
                entry.thumbnail = thumbnail;
                entry.details = Some(details);
            }
            hash_map::Entry::Vacant(vacant_entry) => {
                vacant_entry.insert(YtChan {
                    title: res.snippet.title,
                    description: res.snippet.description,
                    chan_id: res.id,
                    thumbnail,
                    details: Some(details),
                });
            }
        }
    }
}

async fn fetch_subs_to(
    start: usize,
    size: usize,
    sub_list: &mut SubsAndChans,
    login: &LoginState,
    client: &ReqClient,
) {
    let client = client.yt();

    log::trace!("access token obtained");

    let end = start.saturating_add(size);
    log::debug!("got {} subs, need {end}.", sub_list.list.len());
    log::debug!("total is {:?} subs, need {end}.", sub_list.nb_subs);
    while end > sub_list.list.len() && sub_list.nb_subs.unwrap_or(usize::MAX) > sub_list.list.len()
    {
        let call_result = match client
            .list_subs::<SimpleSubRes>(
                login,
                sub_list.next_token.as_deref(),
                GetSubsOrder::Relevance,
            )
            .await
        {
            Ok(res) => res,
            Err(err) => {
                log::error!("Get subs error: {err:#?}");
                sub_list.next_token = None;
                return;
            }
        };
        log::debug!(
            "finished list_subs, got {} results.",
            call_result.items.len()
        );
        log::trace!("call_result: {call_result:#?}");

        // reset the list if needed be
        if sub_list.next_token.is_none() {
            log::debug!("Next token is none => reset");
            // This was the first page
            sub_list.list.clear();
            sub_list.list.reserve(call_result.page_info.total_results);
            sub_list.nb_subs = Some(call_result.page_info.total_results);
        }

        log::trace!("Updating list");
        // update the list
        continue_list(&mut sub_list.list, call_result.items);

        // update the sub list
        sub_list.etag = Some(call_result.etag);
        sub_list.next_token = call_result.next_page_token;
    }

    log::debug!("taking subs from list of size {}.", sub_list.list.len());
    // update all the unknown subs
    let to_update = sub_list
        .list
        .iter()
        .skip(start)
        .take(size)
        .filter(|i| !sub_list.subs.contains_key(*i))
        .map(|i| i.0.as_str())
        .collect::<Vec<_>>();
    log::debug!("Got list to update of size {}.", to_update.len());

    if !to_update.is_empty() {
        log::trace!("have to update: {to_update:?}");
        for section in to_update.chunks(20) {
            let mut page = None;
            loop {
                match client
                    .get_subs_details(login, section, page.as_deref())
                    .await
                {
                    Ok(details) => {
                        log::trace!("successful update: {details:?}");
                        page = details.next_page_token;
                        update_subs(&mut sub_list.subs, &details.items);
                        update_chans(&mut sub_list.all_chans, details.items);
                    }
                    Err(err) => {
                        log::error!("Update subs error: {err:?}");
                        log::info!("params were {{ to_update: page: {page:?}, {to_update:?} }}");
                        break;
                    }
                };
                if page.is_none() {
                    break;
                }
            }
        }
    }
}

async fn load_details(
    sub_list: &mut SubsAndChans,
    login: &LoginState,
    client: &ReqClient,
    ids: &[&str],
) {
    let client = client.yt();

    for section in ids.chunks(20) {
        let mut page = None;
        loop {
            match client
                .get_chans_details(login, section, page.as_deref())
                .await
            {
                Ok(details) => {
                    log::trace!("successful update: {details:?}");
                    page = details.next_page_token;
                    update_chans_details(&mut sub_list.all_chans, details.items);
                }
                Err(err) => {
                    log::error!("Load chan details error: {err:?}");
                    break;
                }
            };
            if page.is_none() {
                break;
            }
        }
    }
}

async fn fetch_chan_vids_to(
    start: usize,
    size: usize,
    playlist_id: &str,
    playlist_list: &mut HashMap<YtPlaylistId, YtChanVids>,
    video_list: &mut HashMap<VideoId, Video>,
    login: &LoginState,
    client: &ReqClient,
) {
    let client = client.yt();

    log::trace!("access token obtained");

    let user_vid_list = playlist_list
        .entry(YtPlaylistId(playlist_id.to_owned()))
        .or_insert(YtChanVids {
            next_token: None,
            vids: vec![],
            nb_vids: None,
            etag: None,
        });

    let end = start.saturating_add(size);

    while end > user_vid_list.vids.len()
        && user_vid_list.nb_vids.unwrap_or(usize::MAX) > user_vid_list.vids.len()
    {
        let call_result = match client
            .list_playlist(login, &playlist_id, user_vid_list.next_token.as_deref())
            .await
        {
            Ok(res) => res,
            Err(err) => {
                log::error!("Get vids error: {err:#?}");
                user_vid_list.next_token = None;
                return;
            }
        };
        log::debug!(
            "finished list_playlist, got {} results.",
            call_result.items.len()
        );
        log::debug!("call_result: {call_result:#?}");

        // reset the list if needed be
        if user_vid_list.next_token.is_none() {
            log::debug!("Next token is none => reset");
            // This was the first page
            user_vid_list.vids.clear();
            user_vid_list
                .vids
                .reserve(call_result.page_info.total_results);
            user_vid_list.nb_vids = Some(call_result.page_info.total_results);
        }

        log::trace!("Updating list");
        // update the list
        user_vid_list.vids.extend(
            call_result
                .items
                .iter()
                .map(|vid| VideoId(vid.snippet.resource_id.video_id.to_owned())),
        );

        for vid in call_result.items {
            let thumbnail = vid
                .snippet
                .thumbnails
                .standard
                .or(vid.snippet.thumbnails.high)
                .or(vid.snippet.thumbnails.maxres)
                .or(vid.snippet.thumbnails.medium)
                .or(vid.snippet.thumbnails.default)
                .map(|t| t.url);
            let video = Video {
                id: vid.snippet.resource_id.video_id.clone(),
                thumbnail: thumbnail,
                title: vid.snippet.title,
                description: vid.snippet.description,
            };
            video_list.insert(VideoId(vid.snippet.resource_id.video_id), video);
        }

        // update the sub list
        user_vid_list.etag = Some(call_result.etag);
        user_vid_list.next_token = call_result.next_page_token;
    }
}

async fn fetch_vid_details(
    video_list: &mut HashMap<VideoId, Video>,
    login: &LoginState,
    client: &ReqClient,
    video_id: &str,
) {
    let client = client.yt();
    let mut page = None;

    loop {
        log::trace!("access token obtained");

        let call_result = match client
            .get_vid_details(login, &[video_id], page.as_deref())
            .await
        {
            Ok(res) => res,
            Err(err) => {
                log::error!("Get vids error: {err:#?}");
                return;
            }
        };
        for vid in call_result.items {
            let thumbnail = vid
                .snippet
                .thumbnails
                .standard
                .or(vid.snippet.thumbnails.high)
                .or(vid.snippet.thumbnails.maxres)
                .or(vid.snippet.thumbnails.medium)
                .or(vid.snippet.thumbnails.default)
                .map(|t| t.url);
            let video = Video {
                id: vid.id.clone(),
                thumbnail: thumbnail,
                title: vid.snippet.title,
                description: vid.snippet.description,
            };
            log::info!("inserting {video:?}");
            video_list.insert(VideoId(vid.id), video);
        }
        page = call_result.next_page_token;
        if page.is_none() {
            break;
        }
    }
}

impl ChannelsStore {
    pub async fn get_subs(&self, start_index: usize, size: usize) -> Vec<YtChan> {
        let mut sub_list = self.subs_chans.lock().await;
        fetch_subs_to(start_index, size, &mut sub_list, &self.login, &self.client).await;

        let selected = sub_list.list.iter().skip(start_index).take(size);
        return selected
            .map(|s| {
                let chan_id = sub_list.subs.get(s);
                let chan = chan_id.and_then(|chan| sub_list.all_chans.get(chan));
                log::trace!(
                    "{s:?} -> {chan_id:?} -> {}",
                    chan.map(|c| c.title.as_str()).unwrap_or("//")
                );
                chan.map(|c| YtChan {
                    details: None,
                    ..c.clone()
                })
                .unwrap_or_else(YtChan::dummy)
            })
            .collect();
    }

    pub async fn get_nb_subs(&self) -> usize {
        let mut sub_list = self.subs_chans.lock().await;
        if sub_list.list.is_empty() {
            fetch_subs_to(0, 1, &mut sub_list, &self.login, &self.client).await;
        }
        sub_list.nb_subs.unwrap_or(0)
    }

    pub(crate) fn new(login: LoginState, client: ReqClient) -> Self {
        Self {
            login,
            client,
            subs_chans: Mutex::new(SubsAndChans {
                list: vec![],
                subs: HashMap::new(),
                all_chans: HashMap::new(),
                next_token: None,
                nb_subs: None,
                etag: None,
            }),
            chans_vids: Mutex::new(HashMap::new()),
            vids_details: Mutex::new(HashMap::new()),
        }
    }

    pub async fn get_chan_details(&self, chan_id: String) -> Option<YtChan> {
        let mut sub_list = self.subs_chans.lock().await;
        if sub_list
            .all_chans
            .get(&chan_id)
            .and_then(|c| c.details.as_ref())
            .is_none()
        {
            load_details(&mut sub_list, &self.login, &self.client, &[&chan_id]).await;
        }
        sub_list.all_chans.get(&chan_id).cloned()
    }

    pub async fn get_chan_vids(
        &self,
        chan_id: String,
        start_index: usize,
        size: usize,
    ) -> Option<Vec<Video>> {
        let subs = self.subs_chans.lock().await;
        let Some(channel) = subs.all_chans.get(&chan_id) else {
            log::debug!("Can't find channel of id {chan_id}");
            return None;
        };
        let mut playlists = self.chans_vids.lock().await;
        let mut videos = self.vids_details.lock().await;
        let playlist_id = &channel.details.as_ref()?.uploads_playlist;
        fetch_chan_vids_to(
            start_index,
            size,
            playlist_id,
            &mut playlists,
            &mut videos,
            &self.login,
            &self.client,
        )
        .await;

        let Some(get) = playlists.get(playlist_id) else {
            log::debug!("The videos for {chan_id} were not loaded");
            return None;
        };
        Some(
            get.vids
                .iter()
                .skip(start_index)
                .take(size)
                .map(|id| videos.get(id).cloned().unwrap_or(Video::dummy()))
                .collect(),
        )
    }

    pub async fn get_vid_details(&self, vid_id: String) -> Option<Video> {
        let mut videos = self.vids_details.lock().await;
        if !videos.contains_key(&vid_id) {
            videos.insert(
                VideoId(vid_id.clone()),
                Video {
                    id: vid_id.clone(),
                    thumbnail: Some("#".into()),
                    title: "???(Request error)".into(),
                    description: "???(Request error)".into(),
                },
            );
            fetch_vid_details(&mut *videos, &self.login, &self.client, &vid_id).await;
        }
        return videos.get(&vid_id).cloned();
    }
}
