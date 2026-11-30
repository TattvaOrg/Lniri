# Lniri Liquid Glass - Complete Setup Template & Configuration Guide

This template contains everything you need to achieve the liquid-glass refraction effect in **Lniri** as showcased in the screenshots. It includes complete configuration files for your compositor, terminals, and wallpaper daemons, plus curated aesthetic presets and troubleshooting advice.

---

## Table of Contents

1. [How the Liquid Glass Effect Works](#1-how-the-liquid-glass-effect-works)
2. [Lniri Compositor Configuration (`config.kdl`)](#2-lniri-compositor-configuration-configkdl)
3. [Terminal Configurations](#3-terminal-configurations)
   - [Kitty (`kitty.conf`)](#kitty-configkittykittyconf)
   - [Alacritty (`alacritty.toml`)](#alacritty-configalacrittyalacrittytoml)
   - [Ghostty (`config`)](#ghostty-configghosttyconfig)
   - [Foot (`foot.ini`)](#foot-configfootfootini)
4. [Wallpaper Daemon Configuration (Mandatory)](#4-wallpaper-daemon-configuration-mandatory)
   - [Option A: Hyprpaper](#option-a-hyprpaper-recommended)
   - [Option B: Swaybg](#option-b-swaybg-lightweight)
   - [Option C: SWWW](#option-c-swww-animated)
5. [Curated Glass Presets](#5-curated-glass-presets)
   - [Preset 1: KWin Glass Rose Look ✨](#preset-1-kwin-glass-rose-look-)
   - [Preset 2: Authentic KWin Glass](#preset-2-authentic-kwin-glass-faithful-port-of-kwin-effects-glass)
   - [Preset 3: Frosted KWin Glass (Subtle Beveled Crystal)](#preset-3-frosted-kwin-glass-subtle-beveled-crystal)
   - [Preset 4: Cyberpunk Neon Rim](#preset-4-cyberpunk-neon-rim-glowing-refractive-glass)
   - [Preset 5: Dolphin Frosted Glass](#preset-5-dolphin-frosted-glass)
   - [Preset 6: Pure Crystal Glass (Zero Tint)](#preset-6-pure-crystal-glass-zero-tint)
6. [Glass Shader Parameters Reference](#6-glass-shader-parameters-reference)
7. [Step-by-Step Setup Guide](#7-step-by-step-setup-guide)
8. [Troubleshooting & FAQ](#8-troubleshooting--faq)

---

## 1. How the Liquid Glass Effect Works

Lniri implements real-time GLSL fragment shaders (`clipped_surface.frag`) to refract background elements. Understanding this architecture prevents the most common setup mistakes:

```
┌────────────────────────────────────────────────────────┐
│  Desktop Wallpaper Layer (Wayland Layer::Background)   │  ◄── Must be active! (hyprpaper / swaybg)
└────────────────────────────────────────────────────────┘
                           │
                           ▼
┌────────────────────────────────────────────────────────┐
│   Lniri Liquid Glass Shader Engine                     │  ◄── Samples wallpaper via `xray true`
│   (Refraction, Curvature SDF, Glow, Fringing)          │      Calculates rounded edges from corner radius
└────────────────────────────────────────────────────────┘
                           │
                           ▼
┌────────────────────────────────────────────────────────┐
│   Transparent Terminal Window                          │  ◄── Terminal opacity must be between 0.4 - 0.7
│   (Kitty / Alacritty / Ghostty with alpha background)  │      Internal app blurs must be disabled
└────────────────────────────────────────────────────────┘
```

> [!IMPORTANT]
> **A wallpaper daemon is mandatory!** In Wayland, if no wallpaper tool is running, the desktop layer is pitch black (`#000000`). Bending pure black pixels results in pure black ($0 \times \text{anything} = 0$), hiding all liquid glass reflections and edge highlights.

---

## 2. Lniri Compositor Configuration (`config.kdl`)

Lniri searches for its config at:
1. `~/.config/lniri/config.kdl`
2. `~/.config/niri/config.kdl`

Add the following rules to your `config.kdl`:

```kdl
// ============================================================================
// 1. DISABLE WHITE BORDER LINES (Pure optical glass without artificial frames)
// ============================================================================
layout {
    focus-ring {
        off
    }
    border {
        off
    }
}

// ============================================================================
// 2. GLOBAL WINDOW CORNER RADIUS (Crucial for curved glass refraction)
// ============================================================================
window-rule {
    geometry-corner-radius 12
    clip-to-geometry true
}

// ============================================================================
// 3. LIQUID GLASS WINDOW RULES
// ============================================================================

// Dolphin File Manager (Liquid Glass Window)
window-rule {
    match app-id="org.kde.dolphin"
    match app-id="dolphin"
    draw-border-with-background false
    background-effect {
        blur true
        xray true
        liquid-glass {
            liquidity 0.8
            refraction-strength 4.5
            power-factor 3.5
            refraction-power 1.5
            glow-weight 0.0
            edge-lighting 0.0
            saturation 1.15
            vibrancy 0.35
            adaptive-dim 0.0
            adaptive-boost 0.0
            physical-refraction 1.0
            lens-distortion 0.15
            fringing 0.5
        }
    }
}

// Kitty Terminal
window-rule {
    match app-id="kitty"
    draw-border-with-background false
    background-effect {
        blur true
        xray true
        liquid-glass {
            liquidity 0.7
            refraction-strength 4.0
            power-factor 3.5
            refraction-power 1.5
            glow-weight 0.0
            edge-lighting 0.5
            saturation 1.1
            vibrancy 0.35
            adaptive-dim 0.15
            adaptive-boost 0.25
            physical-refraction 0.0
            lens-distortion 0.2
            fringing 0.4
        }
    }
}

// Alacritty Terminal
window-rule {
    match app-id="Alacritty"
    draw-border-with-background false
    background-effect {
        blur true
        xray true
        liquid-glass {
            liquidity 0.7
            refraction-strength 4.0
            power-factor 3.5
            refraction-power 1.5
            glow-weight 0.0
            edge-lighting 0.5
            saturation 1.1
            vibrancy 0.35
            adaptive-dim 0.15
            adaptive-boost 0.25
            physical-refraction 0.0
            lens-distortion 0.2
            fringing 0.4
        }
    }
}

// Ghostty Terminal
window-rule {
    match app-id="com.mitchellh.ghostty"
    draw-border-with-background false
    background-effect {
        blur true
        xray true
        liquid-glass {
            liquidity 0.7
            refraction-strength 4.0
            power-factor 3.0
            refraction-power 1.5
            glow-weight 0.12
            edge-lighting 0.8
            saturation 1.1
            vibrancy 0.35
            adaptive-dim 0.15
            adaptive-boost 0.25
            physical-refraction 0.0
            lens-distortion 0.2
            fringing 0.5
        }
    }
}

// Universal Rule (Applies liquid glass to any transparent window)
// window-rule {
//     match app-id=".*"
//     draw-border-with-background false
//     background-effect {
//         blur true
//         xray true
//         liquid-glass {
//             liquidity 0.6
//             refraction-strength 3.5
//             power-factor 4.0
//             refraction-power 1.2
//             glow-weight 0.08
//             edge-lighting 0.6
//             saturation 1.05
//             vibrancy 0.3
//             adaptive-dim 0.15
//             adaptive-boost 0.2
//             fringing 0.4
//         }
//     }
// }


// 3. LIQUID GLASS LAYER RULES (Bars, Panels, Launchers, e.g. Mistbar, Waybar)

layer-rule {
    match namespace="^mistbar.*"
    match namespace="^waybar.*"
    match namespace="^bar.*"
    geometry-corner-radius 12
    background-effect {
        blur true
        xray true // Use xray true for fast wallpaper refraction, or xray false to refract windows beneath
        liquid-glass {
            liquidity 0.7
            refraction-strength 5.0
            power-factor 3.5
            refraction-power 1.8
            edge-thickness 0.20
            edge-lighting 0.8
            glow-weight 0.0
            saturation 1.2
            vibrancy 0.35
            physical-refraction 1.0
            fringing 0.45
        }
    }
}

// ============================================================================
// 4. KEYBINDINGS (Open Kitty)
// ============================================================================
binds {
    Mod+Return hotkey-overlay-title="Open Terminal (Kitty)" { spawn "kitty"; }
    Mod+T hotkey-overlay-title="Open Terminal (Kitty)" { spawn "kitty"; }
}

// ============================================================================
// 4. AUTOSTART WALLPAPER DAEMON
// ============================================================================
spawn-at-startup "hyprpaper"
// Or if you use swaybg:
// spawn-at-startup "swaybg" "-i" "/path/to/wallpaper.png" "-m" "fill"
```

---

## 3. Terminal Configurations

For the glass effect to be visible, your terminal must have transparency enabled and internal blur disabled (so Lniri handles the optical shader rendering).

> [!TIP]
> **For the KWin Glass Rose Look** (pure transparent glass matching the kwin-effects-glass README image), set terminal background opacity to **`0.0`** (fully transparent) and use `blur false` + `xray true` in your window rule.

### Kitty (`~/.config/kitty/kitty.conf`)

### Kitty (`~/.config/kitty/kitty.conf`)

```ini
# Kitty Liquid Glass Settings

# 1. Background Opacity
#    0.50 = standard glass look (semi-transparent, text readable)
#    0.0  = KWin Glass Rose Look (fully transparent — glass shader does everything)
background_opacity 0.0

# 2. Base Background Color (Darker base improves contrast against bright glass)
background #050505

# 3. Enable Dynamic Opacity Shortcuts (Optional: tweak opacity on the fly)
dynamic_background_opacity yes

# 4. Disable Kitty's Internal Blur (CRITICAL: lets Lniri compositor render refraction)
background_blur 0

# 5. Window Padding (Adds spacing between text and glowing glass borders)
window_padding_width 12

# 6. Text dimming
dim_opacity 0.1
```

> [!TIP]
> In Kitty, with `dynamic_background_opacity yes`, you can dynamically adjust opacity using `Ctrl+Shift+A > m` (more transparent) and `Ctrl+Shift+A > l` (less transparent).

---

### Alacritty (`~/.config/alacritty/alacritty.toml`)

```toml
[window]
# Background Opacity
# 0.0  = KWin Glass Rose Look (fully transparent — glass shader does everything)
# 0.50 = standard glass look (semi-transparent, text readable)
opacity = 0.0
blur = false
dynamic_padding = true
padding = { x = 12, y = 12 }

[colors.primary]
background = "#050505"
foreground = "#D8DEE9"
```

---

### Ghostty (`~/.config/ghostty/config`)

```ini
# KWin Glass Rose Look: background-opacity = 0.0 (fully transparent)
# Standard glass look: background-opacity = 0.50
background-opacity = 0.0
background-blur-radius = 0
window-padding-x = 12
window-padding-y = 12
background = #050505
```

---

### Foot (`~/.config/foot/foot.ini`)

```ini
[main]
pad=12x12

[colors]
# KWin Glass Rose Look: alpha=0.0 (fully transparent)
# Standard glass look:  alpha=0.5
alpha=0.0
background=050505
```

---

## 4. Wallpaper Daemon Configuration (Mandatory)

Liquid glass requires an active background image in Wayland's `Layer::Background`.

### Option A: Hyprpaper (Recommended)

1. Create or edit `~/.config/hypr/hyprpaper.conf`:
   ```ini
   # Preload the image into memory
   preload = /home/USERNAME/Pictures/Wallpapers/wallpaper.png

   # Assign wallpaper to all monitors
   wallpaper {
       monitor = 
       path = /home/USERNAME/Pictures/Wallpapers/wallpaper.png
       fit_mode = cover
   }

   # Disable splash text
   splash = false
   ```
   *(Replace `/home/USERNAME/Pictures/Wallpapers/wallpaper.png` with your actual image path).*

2. Test manually:
   ```bash
   killall hyprpaper 2>/dev/null; hyprpaper &
   ```

3. Autostart in `config.kdl`:
   ```kdl
   spawn-at-startup "hyprpaper"
   ```

---

### Option B: Swaybg (Lightweight & Simple)

If you prefer `swaybg` (no config file needed):
```bash
sudo pacman -S --needed swaybg    # Arch / CachyOS
# or: sudo apt install swaybg      # Debian / Ubuntu
# or: sudo dnf install swaybg      # Fedora
```

Autostart directly in `~/.config/lniri/config.kdl`:
```kdl
spawn-at-startup "swaybg" "-i" "/home/USERNAME/Pictures/Wallpapers/wallpaper.png" "-m" "fill"
```

---

### Option C: SWWW (Animated Transitions)

Install `swww` and add to `config.kdl`:
```kdl
spawn-at-startup "swww-daemon"
```
Change wallpapers on the fly with animated transitions:
```bash
swww img /path/to/wallpaper.png --transition-type wipe --transition-duration 2
```

---

## 5. Curated Glass Presets

> [!IMPORTANT]
> These presets use the KWin Glass shader (`mode "kwin-glass"`) which is now the default engine in Lniri. The shader is a faithful port of [kwin-effects-glass](https://github.com/4v3ngR/kwin-effects-glass) by 4v3ngR. Tune values to match your wallpaper — open a [discussion](https://github.com/TattvaOrg/Lniri/discussions) if you need help.

Swap the `liquid-glass { ... }` block in your `config.kdl` to match your personal aesthetic preference:

### Preset 1: KWin Glass Rose Look ✨ (Matches the kwin-effects-glass README image)
*Pure transparent glass — no background blur. The window is fully see-through, showing the wallpaper clearly. The glass bevel and rim provide depth. This is the authentic look from the kwin-effects-glass README (the rose/Konsole terminal image).*

> [!IMPORTANT]
> **Terminal alpha must be `0.0`** (fully transparent) for this look:
> - Kitty: `background_opacity 0.0`
> - Alacritty: `opacity = 0.0`
> - Ghostty: `background-opacity = 0.0`
> - Foot: `alpha=0.0`

```kdl
background-effect {
    blur false          // No blur — pure see-through glass
    xray true           // Sample raw wallpaper directly
    liquid-glass {
        mode "kwin-glass"

        // Refraction & Bevel (kwin-effects-glass faithful values)
        refraction-strength 4.0
        power-factor 3.0
        refraction-bevel-intensity 10.0
        refraction-offset-strength 8.0
        edge-thickness 0.18
        fringing 0.45

        // Rim & Edge
        glow-weight 0.20
        edge-lighting 0.6

        // Color (Oklab perceptual pipeline — keep saturation neutral for pure glass)
        oklab-saturation 1.0
        saturation 1.0
        brightness 1.0
        contrast 1.0
    }
}
```

---

### Preset 2: Authentic KWin Glass (Faithful Port of kwin-effects-glass)
*Snell's Law refraction, caustic bevel normals, corner optical distortion, dual-highlight/shadow rim outlines, and Oklab color space — with mild blur underneath.*

```kdl
background-effect {
    blur true
    xray true
    liquid-glass {
        mode "kwin-glass"
        refraction-strength 4.0
        power-factor 3.0
        refraction-bevel-intensity 10.0
        refraction-offset-strength 8.0
        edge-thickness 0.18
        fringing 0.45
        glow-weight 0.20
        edge-lighting 0.6
        oklab-saturation 1.0
        saturation 1.15
        brightness 1.0
        contrast 1.0
    }
}
```

---

### Preset 3: Frosted KWin Glass (Subtle Beveled Crystal)
*Minimal reflection, razor-sharp clean crystal bevels, and Oklab saturation with zero glare.*

```kdl
background-effect {
    blur true
    xray true
    liquid-glass {
        mode "kwin-glass"
        refraction-strength 2.5
        power-factor 2.5
        refraction-bevel-intensity 8.0
        refraction-offset-strength 6.0
        edge-thickness 0.15
        fringing 0.25
        glow-weight 0.0
        edge-lighting 0.0
        oklab-saturation 1.0
        saturation 1.05
        brightness 1.02
    }
}
```

---

### Preset 4: Cyberpunk Neon Rim (Glowing Refractive Glass)
*Vivid edge illumination and dual highlight/shadow rim masks with rich chromatic dispersion.*

```kdl
background-effect {
    blur true
    xray true
    liquid-glass {
        mode "kwin-glass"
        refraction-strength 5.0
        power-factor 3.5
        refraction-bevel-intensity 14.0
        refraction-offset-strength 10.0
        edge-thickness 0.22
        fringing 0.65
        glow-weight 0.60
        edge-lighting 1.2
        oklab-saturation 1.0
        saturation 1.25
    }
}
```

---

### Preset 5: Dolphin Frosted Glass
*Background blur with Snell's law optical refraction, smooth chromatic dispersion, and natural beveled specular highlights.*

```kdl
// Terminal opacity: 0.50 - 0.70 (e.g. Kitty background_opacity 0.60)
background-effect {
    blur true
    xray true
    liquid-glass {
        mode "liquid"
        liquidity 0.8
        refraction-strength 4.0
        power-factor 3.5
        refraction-power 1.5
        glow-weight 0.05
        edge-lighting 0.5
        saturation 1.15
        vibrancy 0.35
        adaptive-dim 0.0
        adaptive-boost 0.0
        physical-refraction 1.0
        lens-distortion 0.15
        fringing 0.45
    }
}
```

---

### Preset 6: Pure Crystal Glass (Zero Tint)
*100% transparent optical glass — completely clear window showing pure background wallpaper.*

```kdl
// In your terminal config: background_opacity 0.0 (or opacity = 0.0)
liquid-glass {
    mode "liquid"
    liquidity 0.5
    refraction-strength 4.0
    power-factor 3.5
    refraction-power 1.5
    glow-weight 0.0
    edge-lighting 0.5
    saturation 1.1
    vibrancy 0.35
    adaptive-dim 0.0
    adaptive-boost 0.0
    physical-refraction 0.0
    lens-distortion 0.2
    fringing 0.4
}
```

---

### Preset 4: Liquid Prism (README Look)
*Maximum chromatic aberration, vivid edge-lighting, and dramatic optical curvature.*

```kdl
liquid-glass {
    liquidity 0.9
    refraction-strength 4.0
    power-factor 3.5
    refraction-power 1.5
    glow-weight 0.0
    edge-lighting 0.8
    saturation 1.1
    vibrancy 0.35
    adaptive-dim 0.15
    adaptive-boost 0.25
    physical-refraction 0.0
    lens-distortion 0.2
    fringing 0.5
}
```

---

### Preset 5: Frosted Smoked Glass (High Contrast)
*Subtle optical refraction, reduced fringing, and optimized text legibility for coding.*

```kdl
liquid-glass {
    liquidity 0.3
    refraction-strength 2.5
    power-factor 8.0
    refraction-power 1.0
    glow-weight 0.001
    edge-lighting 0.25
    saturation 0.95
    vibrancy 0.15
    adaptive-dim 0.30
    adaptive-boost 0.20
    physical-refraction 0.0
    lens-distortion 0.0
    fringing 0.1
}
```

---

### Preset 6: Cyberpunk Neon Rim
*Intense chromatic dispersion (rainbow prism border) and high vibrancy.*

```kdl
liquid-glass {
    liquidity 0.9
    refraction-strength 5.0
    power-factor 2.5
    refraction-power 1.8
    glow-weight 0.18
    edge-lighting 1.0
    saturation 1.25
    vibrancy 0.45
    adaptive-dim 0.10
    adaptive-boost 0.35
    physical-refraction 0.0
    lens-distortion 0.25
    fringing 0.75
}
```

---

### Preset 7: Subtle Crystal
*Ultra-clean, crisp, minimal distortion.*

```kdl
liquid-glass {
    liquidity 0.1
    refraction-strength 1.8
    power-factor 12.0
    refraction-power 0.8
    glow-weight 0.0001
    edge-lighting 0.2
    saturation 1.0
    vibrancy 0.1
    adaptive-dim 0.2
    adaptive-boost 0.15
    physical-refraction 0.0
    lens-distortion 0.0
    fringing 0.0
}
```

---

## 6. Glass Shader Parameters Reference

| Parameter | Type | Typical Range | Description |
| :--- | :--- | :--- | :--- |
| `mode` | string | `"kwin-glass"` or `"liquid"` | Shader engine mode. `"kwin-glass"` runs the authentic Snell's law + caustic bevel + Oklab saturation pipeline; `"liquid"` runs the organic fluid water-drop pipeline. Defaults to `"liquid"`. |
| `liquidity` | float | `0.0` – `2.0+` | (`mode "liquid"` only) Controls fluid water-drop optics intensity. `0.0` = baseline glass, `1.0` = deep liquid water droplet with optical corner curvature inflation, central wallpaper magnification, and Snell IOR boost (matches kwin-effects-glass liquid_enough.png), `2.0+` = extreme fluid distortion. |
| `refraction-strength` | float | `1.0` – `6.0` | Overall magnitude of the background optical refraction. In `"kwin-glass"` mode, directly determines Index of Refraction ($IOR = 1.0 + \text{strength}$). |
| `power-factor` | float | `2.0` – `15.0` | Falloff curve from the window edge inward (lower = wider glass bevel, higher = concentrated at rim). |
| `refraction-bevel-intensity` | float | `1.0` – `20.0` | (`mode "kwin-glass"`) Controls caustic normal gradient steepness and lens displacement depth. Default `10.0`. |
| `refraction-offset-strength` | float | `1.0` – `20.0` | (`mode "kwin-glass"`) Controls optical corner shift and radial curvature bending. Default `8.0`. |
| `edge-thickness` | float | `0.05` – `0.35` | Meniscus / bevel border width relative to window dimensions. Default `0.18`. |
| `oklab-saturation` | float | `0.0` or `1.0` | (`mode "kwin-glass"`) Set `1.0` to enable perceptually-uniform Oklab color-space saturation. |
| `refraction-power` | float | `0.5` – `2.0` | (`mode "liquid"`) Exponential power applied to the displacement vector. |
| `fringing` | float | `0.0` – `1.0` | Chromatic dispersion (splits red/green/blue wavelengths along refractive curves). |
| `edge-lighting` | float | `0.0` – `1.0` | Dynamically samples and blends the background wallpaper colors onto window borders. |
| `glow-weight` | float | `0.0` – `0.6` | Dual-highlight and shadow rim profile intensity along the glass boundary. |
| `saturation` | float | `0.5` – `1.5` | Color saturation multiplier of the refracted background (processed via Oklab when `oklab-saturation 1.0`). |
| `vibrancy` | float | `0.0` – `0.5` | Color pop and luminance boosting for the glass substrate. |
| `adaptive-dim` | float | `0.0` – `0.5` | Automatically darkens glass over very bright wallpapers to keep dark text readable. |
| `adaptive-boost` | float | `0.0` – `0.5` | Automatically boosts luminance over dark wallpapers. |
| `physical-refraction` | float | `0.0` or `1.0` | (`mode "liquid"`) `0.0` = SDF normal mode (pushes outward); `1.0` = center-directed Snell mode. |
| `lens-distortion` | float | `0.0` – `0.5` | Subtle fish-eye barrel distortion across the window surface. |

> [!TIP]
> **Standalone GLSL Shader**: A ready-to-inspect standalone implementation is also available in [`resources/shaders/kwin-glass.frag`](file:///home/cachy/github-p/github-based/glass/Lniri/resources/shaders/kwin-glass.frag).

---

## 7. Step-by-Step Setup Guide

### Step 1: Install or Update Lniri
Run the official one-liner:
```bash
bash -c "$(curl -fsSL https://raw.githubusercontent.com/AbsolOrg/Lniri/main/install.sh)"
```

### Step 2: Configure Wallpaper
Set up `~/.config/hypr/hyprpaper.conf` with a colorful, high-contrast wallpaper (scenery, anime, or abstract art works best) and launch it:
```bash
hyprpaper &
```

### Step 3: Copy Window Rules to `config.kdl`
Paste the `window-rule` and `geometry-corner-radius` sections from [Section 2](#2-lniri-compositor-configuration-configkdl) into `~/.config/lniri/config.kdl` (or `~/.config/niri/config.kdl`).

### Step 4: Configure Your Terminal
Set transparency to `0.50` and disable internal blur in `~/.config/kitty/kitty.conf` or `~/.config/alacritty/alacritty.toml`.

### Step 5: Reload Lniri Live
Apply all changes immediately without restarting your session:
```bash
lniri msg action load-config-file
```

### Step 6: Launch Terminal
Press **`Mod+T`** or **`Mod+Return`** (or run `kitty &`) to see your liquid glass terminal!

---

## 8. Troubleshooting & FAQ

### Q: Why is my terminal background completely black?
**Cause**: No wallpaper daemon is running in `Layer::Background`.
**Solution**:
1. Check if a wallpaper daemon is running: `pgrep -l "hyprpaper|swaybg|swww"`.
2. Start one: `hyprpaper &` or `swaybg -i /path/to/image.png -m fill &`.
3. Add `spawn-at-startup "hyprpaper"` to your `config.kdl`.

### Q: Why are my window corners sharp rectangles instead of rounded glass?
**Cause**: `geometry-corner-radius` is commented out or disabled.
**Solution**: Ensure your `config.kdl` includes:
```kdl
window-rule {
    geometry-corner-radius 12
    clip-to-geometry true
}
```

### Q: The glass effect works, but text is difficult to read.
**Solution**:
- Increase `adaptive-dim` to `0.25` or `0.30` in `config.kdl`.
- Increase terminal background opacity slightly (e.g. from `0.50` to `0.65` in `kitty.conf`).
- Use bold fonts or a dark base color (`background #050505`).

### Q: How do I remove the white border lines around windows for a pure glass look?
**Solution**:
1. Disable Niri's built-in white focus ring in `config.kdl`:
   ```kdl
   layout {
       focus-ring {
           off
       }
   }
   ```
2. In your `window-rule` under `liquid-glass { ... }`, set `glow-weight 0.0`. This removes the white specular line, leaving only pure refractive glass and natural wallpaper edge-lighting (`edge-lighting 0.5`).

### Q: Mod+T opens Alacritty instead of Kitty.
**Solution**: Change the spawn command in `config.kdl`:
```kdl
Mod+T hotkey-overlay-title="Open Terminal" { spawn "kitty"; }
```
Then run `lniri msg action load-config-file`.
