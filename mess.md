# Messy Window Overview (`window-overview "messy"`)

Lniri includes an optional **macOS Mission Control / Exposé-style** window overview mode that spreads all open windows across your monitor in an organic, non-overlapping layout directly over your desktop wallpaper—with no dock or top bar.

The default niri overview remains completely untouched when this option is omitted or set to `"default"`.

---

## Configuration

### Option 1: Dedicated Keybind (`Mod+Tab` for Messy, `Mod+O` for Default)

Keep `Mod+O` on niri's default overview and bind `toggle-messy-overview;` to `Mod+Tab` in your `binds { ... }` block:

```kdl
binds {
    Mod+O repeat=false { toggle-overview; }
    Mod+Tab repeat=false { toggle-messy-overview; }
}
```

### Option 2: Make `toggle-overview` Always Use Messy Mode

Enable it inside the `overview` block in your `~/.config/niri/config.kdl`:

```kdl
overview {
    window-overview "messy"
}
```

| Value | Behavior |
| :--- | :--- |
| `"default"` *(default)* | Standard niri scrollable workspace overview |
| `"messy"` | Organic Exposé-style spread of all windows across all workspaces on each monitor |

---

## Behavior & Visuals

- **All Workspaces Combined (Per-Monitor)**: Every window across all workspaces on a monitor is gathered into a single screen-wide overview on that monitor.
- **Organic Exposé Packing**:
  - Preserves each window's real aspect ratio and relative proportions (with gentle area compression so smaller windows stay legible).
  - Packs windows into balanced rows with bounded deterministic jitter so the layout feels natural while guaranteeing zero overlap.
- **Clean Wallpaper Backdrop**: Renders your raw `Layer::Background` wallpaper behind the spread windows with no dim/blur backdrop, workspace shadows, dock, or top bar.
- **Smooth Animations**: Uses niri's `overview-open-close` animation to smoothly interpolate each window between its normal position/scale and its messy overview slot.

---

## Controls

- **Open / Close**: `toggle-overview` keybind (default `Mod+O`), touchpad gesture, or `niri msg action toggle-overview`.
- **Hover**: Moving the pointer over a window highlights it with a crisp frame and subtle zoom pop.
- **Focus Window**: Left-clicking a window switches to its workspace (if on another workspace), focuses the window, and closes the overview.
- **Dismiss**: Clicking empty wallpaper space or pressing `Escape` closes the overview.

---

## Implementation Overview

- **Config**: `WindowOverviewStyle` in `niri-config/src/appearance.rs` and `overview.window_overview` in `niri-config/src/misc.rs`.
- **Layout Algorithm**: `compute_messy_layout` in `src/layout/messy_overview.rs`.
- **Rendering & Hit-Testing**: `Monitor::render_messy_overview` and `Monitor::window_under` in `src/layout/monitor.rs`, `Layout` helpers in `src/layout/mod.rs`, and raw wallpaper backdrop handling in `src/niri.rs`.
- **Input**: Empty-space click dismissal and pointer hover tracking in `src/input/mod.rs` and `src/niri.rs`.
