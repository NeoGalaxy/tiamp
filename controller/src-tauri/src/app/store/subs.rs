use std::{
    borrow::Borrow,
    collections::{HashMap, hash_map},
    hash::Hash,
};

use serde::Serialize;
use specta::Type;
use tokio::sync::Mutex;

use crate::app::{
    login::LoginState,
    requests::{
        ReqClient,
        yt::{
            GetSubsOrder,
            subscriptions::{DetailedSubRes, SimpleSubRes},
        },
    },
};

pub struct Inner {
    list: Vec<YtSubId>,
    all_subs: HashMap<YtSubId, YtSub>,
    next_token: Option<String>,
    nb_subs: Option<usize>,
    etag: Option<String>,
}

pub struct SubscriptionsStore {
    login: LoginState,
    client: ReqClient,
    inner: Mutex<Inner>,
}

#[derive(Debug, Clone, Hash, PartialEq, Eq)]
pub struct YtSubId(String);

impl Borrow<String> for YtSubId {
    fn borrow(&self) -> &String {
        &self.0
    }
}

#[derive(Type, Serialize, Clone)]
pub struct YtSub {
    title: String,
    description: String,
    chan_id: String,
    thumbnail: String,
}

impl YtSub {
    pub fn dummy() -> Self {
        Self {
            title: "...".into(),
            description: "Loading error".into(),
            chan_id: "".into(),
            thumbnail: "".into(),
        }
    }
}

fn continue_list(list: &mut Vec<YtSubId>, call_res: Vec<SimpleSubRes>) {
    list.extend(call_res.into_iter().map(|subres| YtSubId(subres.id)));
}

fn update(buffer: &mut HashMap<YtSubId, YtSub>, call_res: Vec<DetailedSubRes>) {
    for res in call_res {
        let thumbnail = (res.snippet.thumbnails.medium)
            .or(res.snippet.thumbnails.default)
            .or(res.snippet.thumbnails.high)
            .map(|t| t.url)
            .unwrap_or("".to_string());
        match buffer.entry(YtSubId(res.id)) {
            hash_map::Entry::Occupied(mut occupied_entry) => {
                let entry = occupied_entry.get_mut();
                entry.title = res.snippet.title;
                entry.description = res.snippet.description;
                entry.chan_id = res.snippet.channel_id;
                entry.thumbnail = thumbnail;
            }
            hash_map::Entry::Vacant(vacant_entry) => {
                vacant_entry.insert(YtSub {
                    title: res.snippet.title,
                    description: res.snippet.description,
                    chan_id: res.snippet.resource_id.channel_id,
                    thumbnail,
                });
            }
        }
    }
}

async fn fetch_to(
    start: usize,
    size: usize,
    sub_list: &mut Inner,
    login: &LoginState,
    client: &ReqClient,
) {
    let client = client.yt();

    let Some(access_token) = login.access_token().await else {
        log::error!("No access token found");
        return;
    };
    log::trace!("access token obtained");

    let end = start.saturating_add(size);
    log::debug!("got {} subs, need {end}.", sub_list.list.len());
    log::debug!("total is {:?} subs, need {end}.", sub_list.nb_subs);
    while end > sub_list.list.len() && sub_list.nb_subs.unwrap_or(usize::MAX) > sub_list.list.len()
    {
        let call_result = match client
            .list_subs::<SimpleSubRes>(
                &access_token,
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
        .filter(|i| !sub_list.all_subs.contains_key(*i))
        .map(|i| i.0.as_str())
        .collect::<Vec<_>>();
    log::debug!("Got list to update of size {}.", to_update.len());

    if !to_update.is_empty() {
        log::trace!("have to update: {to_update:?}");
        let mut page = None;
        loop {
            match client
                .get_subs_details(&access_token, &to_update, page.as_deref())
                .await
            {
                Ok(details) => {
                    log::trace!("successful update: {details:?}");
                    page = details.next_page_token;
                    update(&mut sub_list.all_subs, details.items)
                }
                Err(err) => {
                    log::error!("Update subs error: {err:?}");
                    break;
                }
            };
            if page.is_none() {
                break;
            }
        }
    }
}

impl SubscriptionsStore {
    pub async fn get_subs(&self, start_index: usize, size: usize) -> Vec<YtSub> {
        let mut sub_list = self.inner.lock().await;
        fetch_to(start_index, size, &mut sub_list, &self.login, &self.client).await;
        return sub_list
            .list
            .iter()
            .skip(start_index)
            .take(size)
            .map(|s| {
                sub_list
                    .all_subs
                    .get(s)
                    .cloned()
                    .unwrap_or_else(YtSub::dummy)
            })
            .collect();
    }

    pub async fn get_nb_subs(&self) -> usize {
        let mut sub_list = self.inner.lock().await;
        if sub_list.list.is_empty() {
            fetch_to(0, 1, &mut sub_list, &self.login, &self.client).await;
        }
        sub_list.nb_subs.unwrap_or(0)
    }

    pub(crate) fn new(login: LoginState, client: ReqClient) -> Self {
        Self {
            login,
            client,
            inner: Mutex::new(Inner {
                list: vec![],
                all_subs: HashMap::new(),
                next_token: None,
                nb_subs: None,
                etag: None,
            }),
        }
    }
}
