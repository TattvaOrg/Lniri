use smithay::utils::{Logical, Point, Rectangle, Size};

/// Grid layout for Mission Control-style overview
#[derive(Debug, Clone)]
pub struct GridLayout {
    pub cells: Vec<GridCell>,
    pub total_size: Size<f64, Logical>,
}

/// A single cell in the overview grid
#[derive(Debug, Clone)]
pub struct GridCell {
    pub window_id: u32,
    pub geometry: Rectangle<f64, Logical>,
    pub workspace_index: usize,
    pub title: String,
    pub app_id: String,
}

impl GridLayout {
    /// Calculate grid layout for windows across workspaces
    pub fn calculate(
        windows: Vec<(u32, Rectangle<f64, Logical>, usize, String, String)>,
        output_size: Size<f64, Logical>,
        grid_gap: f64,
        max_thumbnail_size: Option<Size<f64, Logical>>,
    ) -> Self {
        if windows.is_empty() {
            return Self {
                cells: Vec::new(),
                total_size: output_size,
            };
        }

        let window_count = windows.len();

        // Calculate optimal grid dimensions (similar to Mission Control)
        // Try to make it roughly square
        let cols = (window_count as f64).sqrt().ceil() as usize;
        let rows = (window_count as f64 / cols as f64).ceil() as usize;

        // Calculate cell size
        let available_width = output_size.w - grid_gap * (cols as f64 + 1.0);
        let available_height = output_size.h - grid_gap * (rows as f64 + 1.0);

        let cell_width = (available_width / cols as f64).max(100.0);
        let cell_height = (available_height / rows as f64).max(100.0);

        // Apply max thumbnail size if specified
        let cell_width = max_thumbnail_size.map(|m| cell_width.min(m.w)).unwrap_or(cell_width);
        let cell_height = max_thumbnail_size.map(|m| cell_height.min(m.h)).unwrap_or(cell_height);

        let cell_size = Size::new(cell_width, cell_height);

        let mut cells = Vec::with_capacity(window_count);

        for (idx, (window_id, _orig_geo, workspace_index, title, app_id)) in windows.into_iter().enumerate() {
            let row = idx / cols;
            let col = idx % cols;

            let x = grid_gap + col as f64 * (cell_width + grid_gap);
            let y = grid_gap + row as f64 * (cell_height + grid_gap);

            let geometry = Rectangle::new(Point::new(x, y), cell_size);

            cells.push(GridCell {
                window_id,
                geometry,
                workspace_index,
                title,
                app_id,
            });
        }

        let total_width = grid_gap + cols as f64 * (cell_width + grid_gap);
        let total_height = grid_gap + rows as f64 * (cell_height + grid_gap);

        Self {
            cells,
            total_size: Size::new(total_width, total_height),
        }
    }

    /// Calculate layout grouped by workspace (each workspace gets a row/section)
    pub fn calculate_by_workspace(
        windows: Vec<(u32, Rectangle<f64, Logical>, usize, String, String)>,
        output_size: Size<f64, Logical>,
        grid_gap: f64,
        max_thumbnail_size: Option<Size<f64, Logical>>,
    ) -> Self {
        if windows.is_empty() {
            return Self {
                cells: Vec::new(),
                total_size: output_size,
            };
        }

        // Group by workspace
        let mut workspace_windows: std::collections::BTreeMap<usize, Vec<_>> = std::collections::BTreeMap::new();
        for w in windows {
            workspace_windows.entry(w.2).or_default().push(w);
        }

        let workspace_count = workspace_windows.len();
        let mut all_cells = Vec::new();
        let mut current_y = grid_gap;
        let mut max_width = 0.0;

        for (ws_idx, ws_windows) in workspace_windows {
            let ws_window_count = ws_windows.len();
            if ws_window_count == 0 {
                continue;
            }

            // Calculate columns for this workspace
            let cols = (ws_window_count as f64).sqrt().ceil() as usize;
            let cols = cols.max(1);
            let rows = (ws_window_count as f64 / cols as f64).ceil() as usize;

            let available_width = output_size.w - grid_gap * (cols as f64 + 1.0);
            let cell_width = (available_width / cols as f64).max(100.0);
            let cell_height = cell_width * 0.6; // 16:10 aspect ratio

            let cell_width = max_thumbnail_size.map(|m| cell_width.min(m.w)).unwrap_or(cell_width);
            let cell_height = max_thumbnail_size.map(|m| cell_height.min(m.h)).unwrap_or(cell_height);

            let ws_width = grid_gap + cols as f64 * (cell_width + grid_gap);
            max_width = max_width.max(ws_width);

            for (idx, (window_id, _orig_geo, _workspace_index, title, app_id)) in ws_windows.into_iter().enumerate() {
                let row = idx / cols;
                let col = idx % cols;

                let x = grid_gap + col as f64 * (cell_width + grid_gap);
                let y = current_y + grid_gap + row as f64 * (cell_height + grid_gap);

                let geometry = Rectangle::new(Point::new(x, y), Size::new(cell_width, cell_height));

                all_cells.push(GridCell {
                    window_id,
                    geometry,
                    workspace_index: ws_idx,
                    title,
                    app_id,
                });
            }

            current_y += grid_gap + rows as f64 * (cell_height + grid_gap);
        }

        Self {
            cells: all_cells,
            total_size: Size::new(max_width, current_y + grid_gap),
        }
    }
}