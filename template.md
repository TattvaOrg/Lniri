# Lniri Configuration Template (`~/.config/lniri/config.kdl`)

Lniri layers `~/.config/lniri/config.kdl` on top of your base `~/.config/niri/config.kdl`, so your standard Niri config stays clean and `niri validate` continues to work. Use `lniri validate` to validate the combined configuration.

---

## 1. Complete `config.kdl`

```kdl
// Lniri Configuration (Liquid & KWin Glass + Messy Window Overview)
// Save to ~/.config/lniri/config.kdl (layered on top of ~/.config/niri/config.kdl)

// ============================================================================
// KEYBINDS
// ============================================================================

binds {
    // Spread all open windows across all workspaces on the monitor
    Mod+Tab repeat=false { toggle-messy-overview; }

    // Spread only windows belonging to the currently focused application
    Mod+grave repeat=false { toggle-messy-app-overview; }

    // Spread only windows on the currently active workspace
    Ctrl+grave repeat=false { toggle-messy-workspace-overview; }
}

// ============================================================================
// OVERVIEW STYLE (Optional)
// ============================================================================

// Uncomment to make Mod+O (standard overview trigger) also use messy mode:
// overview {
//     window-overview "messy"
// }

// ============================================================================
// WINDOW RULES
// ============================================================================

// Window Rule with KWin Glass Effect (Default: Authentic KWin Glass)
window-rule {
    match app-id=".*"
    background-effect {
        blur true
        xray true
        liquid-glass {
            // Engine mode: "kwin-glass" (authentic kwin-effects-glass) or "liquid" (water-drop fluid)
            mode "kwin-glass"

            // Refraction & Bevel Optics
            refraction-strength 4.0          // Optical refraction strength (IOR = 1.0 + strength)
            power-factor 3.0                 // Curvature steepness (RefractionNormalPow)
            refraction-bevel-intensity 10.0  // Caustic bevel depth & lens magnitude
            refraction-offset-strength 8.0   // Corner optical shift factor
            edge-thickness 0.18              // Meniscus / bevel border width
            fringing 0.45                    // Cauchy chromatic dispersion (RGB fringing)

            // Outline & Lighting
            glow-weight 0.20                 // Dual-highlight / shadow rim profile intensity
            edge-lighting 0.6                // Natural wallpaper edge illumination

            // Perceptual Color Pipeline
            oklab-saturation 1.0             // 1.0 = enable Oklab color-space saturation
            saturation 1.15                  // Perceptual color saturation
            brightness 1.0                   // Brightness adjustment
            contrast 1.0                     // Contrast adjustment
        }
    }
}

// ============================================================================
// LAYER SHELL RULES (Bars, Docks, Launchers)
// ============================================================================

layer-rule {
    match namespace="^mistbar.*"
    match namespace="^waybar.*"
    match namespace="^bar.*"
    geometry-corner-radius 12
    background-effect {
        blur true
        xray true // Set xray false if you want the bar to refract windows underneath
        liquid-glass {
            mode "kwin-glass"
            refraction-strength 4.5
            power-factor 3.2
            refraction-bevel-intensity 12.0
            refraction-offset-strength 8.0
            edge-thickness 0.20
            fringing 0.45
            edge-lighting 0.8
            glow-weight 0.25
            oklab-saturation 1.0
            saturation 1.2
        }
    }
}

// Drizzle Dock (https://github.com/TattvaOrg/drizzle) — `drizzle liquid` theme
layer-rule {
    match namespace="drizzle-liquid"
    geometry-corner-radius 24
    background-effect {
        blur false
        xray true
        liquid-glass {
            mode "liquid"
            liquidity 0.8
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
    }
}
```

---

## 2. Detailed Reference

### Messy Window Overview Binds
| Keybind | Action | Behavior |
| :--- | :--- | :--- |
| `Mod+Tab` | `toggle-messy-overview` | Spreads all open windows across all workspaces on each monitor |
| `Mod+grave` (`Mod+\``) | `toggle-messy-app-overview` | Spreads only windows matching the currently focused window's `app-id` |
| `Ctrl+grave` (`Ctrl+\``) | `toggle-messy-workspace-overview` | Spreads only windows on the currently active workspace |

- Clicking any window in messy view switches to its workspace (if needed), focuses it, and smoothly closes back to the desktop.
- Clicking empty space or pressing `Escape` dismisses messy view directly.

### Background Effect Options
- `blur true|false`: Enables Kawase background blur behind the surface.
- `xray true|false`: Samples the desktop wallpaper directly (`true`) instead of composited windows underneath (`false`).
- `liquid-glass`:
  - `mode "kwin-glass"` | `"liquid"`: Chooses between crisp bevel refraction (`kwin-glass`) or fluid water-drop refraction (`liquid`).
  - `refraction-strength`, `power-factor`, `refraction-bevel-intensity`, `refraction-offset-strength`, `edge-thickness`: Control lens curvature, bevel depth, and corner refraction.
  - `fringing`: Chromatic dispersion along glass edges.
  - `glow-weight`, `edge-lighting`: Rim highlight and ambient edge lighting intensity.
  - `oklab-saturation`, `saturation`, `brightness`, `contrast`: Perceptual color grading applied to the refracted background.

---

## 3. Alternative Curated Presets

Copy any of these `liquid-glass { ... }` blocks into your `window-rule` above:

### Preset A: Fluid Water-Drop (`liquid`)
```kdl
liquid-glass {
    mode "liquid"
    liquidity 0.8
    refraction-strength 4.0
    power-factor 3.5
    refraction-power 1.5
    glow-weight 0.0
    edge-lighting 0.0
    saturation 1.15
    vibrancy 0.35
    physical-refraction 1.0
    lens-distortion 0.15
    fringing 0.45
}
```

### Preset B: Frosted KWin Glass
```kdl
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
```

### Preset C: Neon Rim
```kdl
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
```
