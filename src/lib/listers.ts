import { listen, type EventCallback, type Options as EventOptions } from "@tauri-apps/api/event";

import type { ChangeVidEvent } from "../bindings";

export default {
    changeVid: (listener: EventCallback<ChangeVidEvent>, options?: EventOptions) => {
        listen('change_vid', listener, options)
    }
}