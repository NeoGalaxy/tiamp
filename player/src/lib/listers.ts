import { listen, type EventCallback, type Options as EventOptions } from "@tauri-apps/api/event";

import type { ChangeVidEvent, SeekEvent, SetPlayingEvent } from "../bindings";

export default {
    changeVid: (listener: EventCallback<ChangeVidEvent>, options?: EventOptions) => {
        listen('change_vid', listener, options)
    },
    setPlaying: (listener: EventCallback<SetPlayingEvent>, options?: EventOptions) => {
        listen('set_playing', listener, options)
    },
    seek: (listener: EventCallback<SeekEvent>, options?: EventOptions) => {
        listen('seek', listener, options)
    },
}