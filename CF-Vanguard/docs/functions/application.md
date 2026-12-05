# Application entry points

[Function index](../functions.md)

## `src/main.rs`

Source: [src/main.rs](../../src/main.rs).

| Function | Responsibility | Implementation |
| --- | --- | --- |
| `application_icon` | Defers macOS icons to the native ICNS installer; supplies embedded 16/32/64 RGBA data on other platforms. | [src/main.rs](../../src/main.rs#L14) |
| `window_conf` | Returns the window title, initial 1440 × 960 size, resize support, high-DPI configuration, and the custom icon. | [src/main.rs](../../src/main.rs#L28) |
| `main` | Awaits `App::load`, then draws the application and yields to the next Macroquad frame continuously. | [src/main.rs](../../src/main.rs#L42) |

## `src/story.rs`

Source: [src/story.rs](../../src/story.rs).

| Function | Responsibility | Implementation |
| --- | --- | --- |
| `SchoolRoute::name` | Returns the displayed school name for a route. | [src/story.rs](../../src/story.rs#L13) |
| `SchoolRoute::rival` | Returns the route's reversed rival, clan, and boss-card tuple for the Link Joker chapter. | [src/story.rs](../../src/story.rs#L21) |

## `src/platform.rs`

Source: [src/platform.rs](../../src/platform.rs).

| Function | Responsibility | Implementation |
| --- | --- | --- |
| `install_application_icon` | On macOS, initializes an NSImage from embedded ICNS bytes and sets it on NSApplication on the UI thread, retaining all image sizes; no-op on other platforms. | [src/platform.rs](../../src/platform.rs#L62) |
| `resource_roots` | Orders and deduplicates executable, macOS Resources, moved Cargo checkout, build-time checkout, and working-directory roots for artwork and effects. | [src/platform.rs](../../src/platform.rs#L5) |
| `tests::portable_resources_take_priority_over_checkout_and_working_directory` | Checks portable executable layouts with and without the Windows extension, including paths with spaces. | [src/platform.rs](../../src/platform.rs#L69) |
| `tests::mac_bundle_and_moved_cargo_checkout_remain_discoverable` | Preserves Mac Resources and moved Cargo layouts without duplicate roots. | [src/platform.rs](../../src/platform.rs#L90) |
