# Mission Control-Style Overview Usage Guide

Lniri now includes a configurable Mission Control-style window overview ("mess" style) that displays all open windows in a beautiful grid with KWin Glass refraction effects.

## Quick Start

### 0. Install Lniri (with the new overview feature)

**Option A: Install from local source (recommended for development)**
```bash
cd /home/cachy/github-p/github-based/Lniri
sudo ./install.sh --local
```

**Option B: Install from upstream source (downloads Niri)**
```bash
cd /home/cachy/github-p/github-based/Lniri
sudo ./install.sh --source
```

**Option C: Check system compatibility first**
```bash
./install.sh --check
```

### 1. Enable in Config

Add the following to your `~/.config/lniri/config.kdl`:

```kdl
overview {
    zoom 0.5
    backdrop-color "#1a1a1aff"
    lniri-overview {
        style "mess"
        grid-gap 16
        animation-duration 200
        show-workspace-labels true
        glass {
            mode "kwin-glass"
            refraction-strength 3.0
            power-factor 3.0
            refraction-bevel-intensity 8.0
            refraction-offset-strength 6.0
            edge-thickness 0.15
            fringing 0.35
            glow-weight 0.15
            edge-lighting 0.5
            oklab-saturation 1.0
            saturation 1.0
            brightness 1.0
            contrast 1.0
        }
    }
}
```

### 2. Bind a Key

Add a keybinding to your Niri config to trigger the overview:

```kdl
bind "Super+Tab" { Action "lniri-overview"; }
```

Or use a function key:
```kdl
bind "F3" { Action "lniri-overview"; }
```

### 3. Reload Config

After editing, reload the configuration:
```bash
lniri msg action load-config-file
```

## Configuration Options

### Overview Block (`overview`)

| Option | Type | Default | Description |
|--------|------|---------|-------------|
| `zoom` | float | `0.5` | Zoom level for Niri's built-in overview |
| `backdrop-color` | color | `#1a1a1aff` | Background color for built-in overview |
| `lniri-overview` | block | — | Lniri-specific Mission Control settings |

### Lniri Overview Block (`lniri-overview`)

| Option | Type | Default | Description |
|--------|------|---------|-------------|
| `style` | string | `"default"` | `"default"` (Niri linear) or `"mess"` (Mission Control grid) |
| `grid-gap` | float | `16` | Gap between window thumbnails in pixels |
| `animation-duration` | float | `200` | Animation duration in milliseconds |
| `show-workspace-labels` | bool | `true` | Show workspace grouping labels |
| `glass` | block | — | Glass effect parameters for thumbnails |

### Glass Block (`glass`)

| Parameter | Range | Default | Description |
|-----------|-------|---------|-------------|
| `mode` | `"liquid"` \| `"kwin-glass"` | `"kwin-glass"` | Shader engine |
| `refraction-strength` | `0-100` | `3.0` | Optical refraction intensity |
| `power-factor` | `1-10` | `3.0` | Edge falloff curve |
| `refraction-bevel-intensity` | `0-100` | `8.0` | Caustic bevel depth |
| `refraction-offset-strength` | `0-100` | `6.0` | Corner optical distortion |
| `edge-thickness` | `0-100` | `0.15` | Refractive border width |
| `fringing` | `0-100` | `0.35` | Chromatic dispersion (RGB split) |
| `glow-weight` | `-100-100` | `0.15` | Rim highlight intensity |
| `edge-lighting` | `0-100` | `0.5` | Dynamic edge illumination |
| `oklab-saturation` | `0-100` | `1.0` | Oklab perceptual saturation |
| `saturation` | `0-100` | `1.0` | Color saturation multiplier |
| `brightness` | `0-100` | `1.0` | Brightness multiplier |
| `contrast` | `0-100` | `1.0` | Contrast multiplier |

## Usage

1. **Open Overview**: Press your bound key (e.g., `Super+Tab` or `F3`)
2. **Navigate**: 
   - Mouse: Click any window thumbnail to focus it
   - Keyboard: Arrow keys to navigate, `Enter` to select, `Escape` to close
3. **Close**: Press the bound key again, `Escape`, or click the background

## Visual Comparison

| Style | Description |
|-------|-------------|
| `"default"` | Niri's built-in linear workspace strip overview |
| `"mess"` | Mission Control-style grid with glass effects |

## Presets

### Subtle Glass (Minimal Distortion)
```kdl
glass {
    mode "kwin-glass"
    refraction-strength 2.0
    refraction-bevel-intensity 5.0
    edge-thickness 0.10
    fringing 0.20
    glow-weight 0.10
    edge-lighting 0.3
}
```

### Strong Glass (Pronounced Refraction)
```kdl
glass {
    mode "kwin-glass"
    refraction-strength 4.5
    refraction-bevel-intensity 12.0
    edge-thickness 0.20
    fringing 0.50
    glow-weight 0.25
    edge-lighting 0.8
}
```

### Frosted Glass (With Blur)
```kdl
glass {
    mode "kwin-glass"
    refraction-strength 3.0
    refraction-bevel-intensity 8.0
    edge-thickness 0.15
    fringing 0.35
    glow-weight 0.15
    edge-lighting 0.5
}
```

## Troubleshooting

### Overview Doesn't Open
1. Check config syntax: `lniri validate`
2. Verify keybinding: `lniri msg action list | grep lniri-overview`
3. Check logs: `journalctl --user -u lniri -f`

### Glass Effects Not Visible
1. Ensure windows have transparent backgrounds (terminals work best)
2. Check `draw-border-with-background false` in window rules
3. Verify `geometry-corner-radius` is set (required for glass refraction)

### Performance Issues
- Reduce `grid-gap` if too many windows
- Lower `refraction-strength` and `refraction-bevel-intensity`
- Disable `show-workspace-labels` for large workspaces

## Technical Details

The overview is implemented as a layer-shell overlay surface that:
1. Captures window thumbnails via the existing `FramebufferEffect` pipeline
2. Arranges them in a responsive grid (auto-calculates rows/columns)
3. Applies KWin Glass shader to each thumbnail for real-time refraction
4. Animates with smooth zoom-in/out and fade transitions

The implementation lives entirely in Lniri's overlay files, so it survives upstream Niri updates without modification.

## Files Modified

- `niri-config/src/appearance.rs` — Config types for overview
- `niri-config/src/misc.rs` — Extended Niri's Overview struct
- `src/overview/mod.rs` — Main overview logic
- `src/overview/grid.rs` — Grid layout algorithms
- `flake.nix` — Build integration
- `config.kdl` — Example configuration
