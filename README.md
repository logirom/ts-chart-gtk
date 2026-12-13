# ts-chart-gtk

A time-series charting widget for [GTK4](https://www.gtk.org/), written in Rust.

`ts_chart` provides a `Chart` widget for plotting one or more series of
`(x, y)` points. It is designed for time-series data, where `x` is a Unix
timestamp in milliseconds, and supports multiple panes, each holding its own
set of series.

## Features

- Multiple vertically-stacked **panes**, each with independent series
- Interactive zooming and panning:
  - Scroll to zoom in/out
  - `Shift` + scroll to pan horizontally
  - Drag to select an x-range and zoom into it on release
  - Triple-click to reset the view to the full data range
- Hover to inspect the closest value of every visible series
- Optional right-click **context menu** to toggle series visibility
- Per-series colors via the `Rgb` type
- Configurable background color and padding via `ChartSettings`

## Requirements

- Rust 1.98 or newer (the project uses edition 2024)
- GTK4 development libraries

  | Platform          | Install                              |
  |-------------------|--------------------------------------|
  | Debian / Ubuntu   | `sudo apt install libgtk-4-dev`      |
  | Fedora            | `sudo dnf install gtk4-devel`        |
  | Arch              | `sudo pacman -S gtk4`                |
  | Windows (MSYS2)   | `pacman -S mingw-w64-x86_64-gtk4`    |

## Usage

Add the dependency to your `Cargo.toml`:

```toml
[dependencies]
ts_chart = "0.1"
```

Create a chart and add data:

```rust
use ts_chart::Chart;
use ts_chart::ChartSettings;
use ts_chart::chart_settings::Rgb;

fn main() {
    // Build the widget (it is a gtk::Widget).
    let chart = Chart::default();

    // Optional appearance/interaction settings.
    let mut settings = ChartSettings::new();
    settings.show_context_menu = true;
    chart.apply_settings(settings);

    // Add a series (id = 1) to pane 0.
    chart.add_series(1, "temperature", 0, Rgb::red());

    // Append points; x is a Unix timestamp in milliseconds.
    chart.add_data_point(1, 1_700_000_000_000.0, 21.5);
    chart.add_data_points(1, &vec![
        (1_700_000_060_000.0, 21.8),
        (1_700_000_120_000.0, 22.1),
    ]);

    // Fit the view to the new data and redraw.
    chart.refresh();
}
```

`Chart` is a `gtk::Widget`, so it can be added to any GTK container such as a
`gtk::Box` or `gtk::Window` like any other widget.

## Data model

- A **pane** is identified by a `u32` id and is rendered as a horizontal band of
  the chart.
- A **series** is identified by a `u32` id and belongs to exactly one pane.
- Each series has a label, a color (`Rgb`), and a list of `(x, y)` points.
- Points must be appended in ascending `x` order; the widget uses binary search
  to locate the nearest point and to filter the visible x-range.

### Chart API

| Method                          | Description                            |
|---------------------------------|----------------------------------------|
| `add_series(id, label, pane_id, color)` | Add (or replace) a series in a pane |
| `add_data_point(series, x, y)`  | Append a single point                  |
| `add_data_points(series, data)` | Append multiple points                 |
| `refresh()`                     | Recompute bounds and redraw            |
| `clear()`                       | Remove all data                        |
| `show_range(start, end)`        | Highlight an x-range on all panes      |
| `set_series_visible(series, visible)` | Show or hide a series             |
| `hide_series(series)`           | Hide a series                          |
| `show_series(series)`           | Show a series                          |
| `series_names()`                | List `(id, label)` for all series      |
| `series_names_for_pane(pane_id)` | List `(id, label)` for one pane       |
| `apply_settings(settings)`      | Apply appearance/interaction settings  |

### ChartSettings

| Field               | Type   | Default | Description                             |
|---------------------|--------|---------|-----------------------------------------|
| `bg_color`          | `Rgb`  | white   | Background color                        |
| `padding`           | `f64`  | `10.0`  | Padding (px) around the series          |
| `show_context_menu` | `bool` | `false` | Enable the right-click series menu      |

`Rgb` offers named colors (`red`, `green`, `blue`, `orange`, ...) plus
`Rgb::from_rgb(r, g, b)` for arbitrary values in the 0–255 range.

## Building and testing

```sh
cargo build      # build the library
cargo test       # run the unit tests
cargo doc --open # generate and browse the API documentation
```

## License

MIT
