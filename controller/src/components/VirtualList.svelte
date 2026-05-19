<script module>
    export type SnapContent<T> = {
        start: number;
        buff: T[] | undefined;
        height: number | undefined;
        scroll: number;
    };
</script>

<script lang="ts" generics="T">
    import type { Snippet } from "svelte";
    let {
        get_items,
        nb_items,
        item_snip,
        loading_snip,
        item_size,
        gap,
        available_area,
        scrolled,
    }: {
        get_items: (start: number, size: number) => Promise<T[] | undefined>;
        nb_items?: number;
        item_snip: Snippet<[{ x: number; y: number }, T, number]>;
        loading_snip: Snippet;
        item_size: { width: number; height: number };
        gap: { x: number; y: number };
        available_area: { width: number; height: number };
        scrolled: HTMLElement;
    } = $props();

    // $inspect(item_size).with((kind, v) => console.log("item_size:", kind, v));
    // $inspect(gap).with((kind, v) => console.log("gap:", kind, v));

    // $inspect(available_area).with((kind, v) =>
    //     console.log("available_area:", kind, v),
    // );

    let scroll_y = $state(0);
    $effect(() => {
        scrolled?.addEventListener("scroll", (_) => {
            scroll_y = scrolled.scrollTop;
        });
    });
    // $inspect(scroll_y).with((t, val) => console.log("scroll:", t, val));

    let first_item_displayed = $state(0);
    let items_buffer = $state(undefined as T[] | undefined);

    let nb_per_line = $derived(
        Math.floor(available_area.width / (item_size.width + gap.x)),
    );
    // $inspect(nb_per_line).with((kind, v) =>
    //     console.log("nb_per_line:", kind, v),
    // );
    let nb_lines = $derived(
        nb_items ? Math.ceil(nb_items / nb_per_line) : undefined,
    );
    let container_height = $derived(
        items_buffer === undefined
            ? undefined
            : (nb_lines ?? Math.ceil(items_buffer.length / nb_per_line) + 10) *
                  (item_size.height + gap.y) +
                  gap.y,
    );

    let getting = false;
    let todo: [number, number] = [0, 0];

    // By-hand virtualization
    const updateLoop = async () => {
        let [start, end] = todo;
        let data = await get_items(start, end - start);
        if (data === undefined) {
            getting = false;
            return;
        }
        items_buffer = data;
        first_item_displayed = start;
        if (todo[0] != start || todo[1] != end) {
            // the bounds changed during the await, but no update was run
            return updateLoop();
        }
        getting = false;
    };
    let updateSubs = (start: number, end: number) => {
        todo = [start, end];
        if (getting) {
            // An update is already running, let's not create another yet
            return;
        }
        getting = true;
        updateLoop();
    };

    $effect(() => {
        const nb_preload = 2;
        const y_start = Math.floor(scroll_y / (item_size.height + gap.y));
        const y_end = Math.ceil(
            (scroll_y + (available_area.height ?? 0)) /
                (item_size.height + gap.y),
        );
        updateSubs(
            Math.max(0, (y_start - nb_preload) * nb_per_line),
            (y_end + nb_preload) * nb_per_line,
        );
    });

    // State recovering

    export const capture = (): SnapContent<T> => {
        return {
            start: first_item_displayed,
            buff: items_buffer,
            height: container_height,
            scroll: scroll_y,
        };
    };
    export const restore = (value: SnapContent<T>) => {
        // nb_items = value.;
        first_item_displayed = value.start;
        items_buffer = value.buff;
        container_height = value.height;
        setTimeout(() => {
            scrolled.scrollTop = value.scroll;
            scroll_y = value.scroll;
            // hideous...
        }, 100);
    };
</script>

<svelte:window bind:scrollY={scroll_y} />
<div
    class="container"
    style:height={container_height === undefined
        ? "unset"
        : `${container_height}px`}
    style:width={available_area.width}
>
    {#if items_buffer !== undefined}
        {#each items_buffer as it, i}
            {@render item_snip(
                {
                    x:
                        ((i + first_item_displayed) % nb_per_line) *
                        (available_area.width / nb_per_line),
                    y:
                        Math.floor((i + first_item_displayed) / nb_per_line) *
                        (item_size.height + gap.y),
                },
                it,
                i,
            )}
        {/each}
    {:else}
        {@render loading_snip()}
    {/if}
</div>

<style>
    .container {
        position: relative;
    }
</style>
