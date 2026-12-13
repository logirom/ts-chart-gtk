mod imp;
mod series;
mod rect;
mod pane;
pub mod chart_settings;


use gio::glib::subclass::types::ObjectSubclassIsExt;
use gtk::glib;
use crate::chart_settings::Rgb;
pub use crate::chart_settings::ChartSettings;

glib::wrapper! {
    /// A GTK widget for plotting time-series data.
    ///
    /// A [`Chart`] contains one or more *panes*, each of which can hold one or more
    /// *series*. Series are identified by a unique `u32` id and are assigned to a
    /// pane (also a `u32` id) via [`add_series`](Chart::add_series). Data points are
    /// added per-series and are expected to be appended in ascending `x` order
    /// (`x` is typically a Unix timestamp in milliseconds).
    ///
    /// # Example
    ///
    /// ```no_run
    /// use ts_chart::Chart;
    /// use ts_chart::chart_settings::Rgb;
    ///
    /// let chart = Chart::default();
    /// chart.add_series(1, "temperature", 0, Rgb::red());
    /// chart.add_data_point(1, 1_700_000_000_000.0, 21.5);
    /// chart.refresh();
    /// ```
    pub struct Chart(ObjectSubclass<imp::Chart>)
        @extends gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

impl Chart {
    /// Replaces the chart's [`ChartSettings`] and redraws.
    pub fn apply_settings(&self, settings: ChartSettings) { self.imp().apply_settings(settings); }

    /// Adds a series with the given `id` and `label` to the pane `pane_id`,
    /// creating the pane if it does not yet exist.
    ///
    /// Adding a series with an already-existing `id` replaces that series.
    pub fn add_series(&self, id: u32, label: &str, pane_id: u32, color: Rgb) { self.imp().add_series(id, pane_id, label, color); }

    /// Appends a single `(x, y)` point to the series identified by `series`.
    ///
    /// `x` is typically a Unix timestamp in milliseconds. Points should be
    /// appended in ascending `x` order. Does nothing if the series does not
    /// exist.
    pub fn add_data_point(&self, series: u32, x: f64, y: f64) { self.imp().add_data_point(series, x, y); }

    /// Appends multiple points to the series identified by `series`.
    ///
    /// See [`add_data_point`](Chart::add_data_point) for the expected ordering
    /// of `x` values. Does nothing if the series does not exist.
    pub fn add_data_points(&self, series: u32, data: &Vec<(f64, f64)>) { self.imp().add_data_points(series, data); }

    /// Recalculates the visible data bounds and redraws the chart.
    ///
    /// Call this after adding or changing data so the new points are fitted to
    /// the view.
    pub fn refresh(&self) { self.imp().refresh(); }

    /// Removes all data from every series and resets the visible bounds.
    pub fn clear(&self) { self.imp().clear(); }

    /// Highlights the x-range `[start, end]` on every pane.
    pub fn show_range(&self, start: f64, end: f64) { self.imp().show_range(start, end); }

    /// Shows or hides the series identified by `series`.
    pub fn set_series_visible(&self, series: u32, visible: bool) { self.imp().set_series_visible(series, visible); }

    /// Hides the series identified by `series`.
    pub fn hide_series(&self, series: u32) { self.imp().set_series_visible(series, false); }

    /// Shows the series identified by `series`.
    pub fn show_series(&self, series: u32) { self.imp().set_series_visible(series, true); }

    /// Returns `(id, label)` pairs for every series, sorted by `id`.
    pub fn series_names(&self) -> Vec<(u32, String)> { self.imp().series_names() }

    /// Returns `(id, label)` pairs for the series in the pane `pane_id`,
    /// sorted by `id`.
    ///
    /// Returns an empty vector if the pane does not exist.
    pub fn series_names_for_pane(&self, pane_id: u32) -> Vec<(u32, String)> { self.imp().series_names_for_pane(pane_id) }
}

impl Default for Chart {
    fn default() -> Self {
        glib::Object::new()
    }
}
