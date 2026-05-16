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
        let thumbnail = (res.snippet.thumbnails.high)
            .or(res.snippet.thumbnails.medium)
            .or(res.snippet.thumbnails.default)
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

async fn fetch_to(needed_len: usize, sub_list: &mut Inner, login: &LoginState, client: &ReqClient) {
    log::debug!("Fetching until index {needed_len}");
    let client = client.yt();
    while needed_len > sub_list.list.len()
        && sub_list.nb_subs.unwrap_or(usize::MAX) > sub_list.list.len()
    {
        let Some(access_token) = login.access_token().await else {
            log::error!("No access token found");
            return;
        };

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
                log::error!("Get subs error: {err:?}");
                sub_list.next_token = None;
                return;
            }
        };
        log::debug!("call_result: {call_result:?}");

        // reset the list if needed be
        if sub_list.next_token.is_none() {
            // This was the first page
            sub_list.list.clear();
            sub_list.list.reserve(call_result.page_info.total_results);
            sub_list.nb_subs = Some(call_result.page_info.total_results);
        }

        // update all the unknown subs
        {
            let to_update = call_result
                .items
                .iter()
                .filter(|i| sub_list.all_subs.contains_key(&i.id))
                .map(|i| i.id.as_str())
                .collect::<Vec<_>>();

            if !to_update.is_empty() {
                log::debug!("have to update: {to_update:?}");

                match client.get_subs_details(&access_token, &to_update).await {
                    Ok(details) => {
                        log::debug!("successful update: {details:?}");
                        update(&mut sub_list.all_subs, details.items)
                    }
                    Err(err) => {
                        log::error!("Update subs error: {err:?}");
                    }
                };
            }
        }

        // update the list
        continue_list(&mut sub_list.list, call_result.items);

        // update the sub list
        sub_list.etag = Some(call_result.etag);
        sub_list.next_token = call_result.next_page_token;
    }
}

impl SubscriptionsStore {
    pub async fn get_subs(&self, start_index: usize, size: usize) -> Vec<YtSub> {
        let mut sub_list = self.inner.lock().await;
        fetch_to(
            start_index.saturating_add(size),
            &mut sub_list,
            &self.login,
            &self.client,
        )
        .await;
        return sub_list
            .list
            .iter()
            .map(|s| {
                sub_list
                    .all_subs
                    .get(s)
                    .cloned()
                    .unwrap_or_else(YtSub::dummy)
            })
            .collect();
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
