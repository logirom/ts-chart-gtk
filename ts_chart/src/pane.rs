use std::{collections::HashMap, f64::consts::PI};
use cairo::Context;
use chrono::DateTime;

use crate::{chart_settings::{Rgb}, rect::Rect, series::Series};

/// Font size (cairo points) for the hover value labels.
const LABEL_FONT_SIZE: f64 = 14.0;
/// Vertical gap between stacked value labels, in pixels.
const LABEL_PADDING: f64 = 4.0;

pub(crate) struct Pane {
    pub id: u32,
    series: HashMap<u32, Series>,
    pub view_data_bounds: Rect,
    view_rect: Rect,
    range_to_show: Option<(f64, f64)>
}

impl Pane {
    pub fn new(id: u32) -> Self {
        Pane {
            id: id,
            series: HashMap::new(),
            view_data_bounds: Rect::new(),
            view_rect: Rect::new(),
            range_to_show: None
        }
    }

    pub fn add_series(&mut self, id: u32, label: &str, color: Rgb) {
        let _old = self.series.insert(id, Series::new(label, color));
    }

    pub fn set_series_visible(&mut self, id: u32, visible: bool) {
        if let Some(s) = self.series.get_mut(&id) {
            s.set_visible(visible);
        }
    }

    pub fn series_names(&self) -> Vec<(u32, String)> {
        let mut names: Vec<(u32, String)> = self.series.iter()
            .map(|(id, s)| (*id, s.label.clone()))
            .collect();
        names.sort_by(|a, b| a.0.cmp(&b.0));
        names
    }

    pub fn series_info(&self) -> Vec<(u32, String, bool)> {
        let mut info: Vec<(u32, String, bool)> = self.series.iter()
            .map(|(id, s)| (*id, s.label.clone(), s.visible))
            .collect();
        info.sort_by(|a, b| a.0.cmp(&b.0));
        info
    }

    pub fn add_data_point(&mut self, series: u32, x: f64, y: f64) {
        if let Some(s) = self.series.get_mut(&series) {
            s.append(x, y);
        }
    }
    pub fn add_data_points(&mut self, series: u32, data: &Vec<(f64, f64)>) {
        if let Some(s) = self.series.get_mut(&series) {
            s.reserve(data.len());
            for (x, y) in data {
                s.append(*x, *y);
            }
        }
    }

    pub fn reset_view_data_bounds(&mut self){
        self.view_data_bounds = self.series.iter()
            .filter(|(_, s)| s.visible)
            .fold(Rect::new(), |acc, (_, s)| acc.union(&s.get_origin_bounds()));
        for s in self.series.iter_mut() {
            s.1.update_view_data_bounds(&self.view_data_bounds);
        }
    }

    pub fn clear(&mut self) {
        for s in self.series.iter_mut() {
            s.1.clear();
        }
        self.view_data_bounds = Rect::new();
    }

    pub fn set_view_rect(&mut self, view_rect: Rect) {
        self.view_rect = view_rect;
    }

    pub fn contains_y(&self, y: f64) -> bool {
        y >= self.view_rect.min_y && y <= self.view_rect.max_y
    }

    pub fn pixel_to_data_x(&self, pixel_x: f64) -> f64 {
        if self.view_rect.width() <= 0. || self.view_data_bounds.width() <= 0. {
            return 0.;
        }
        let scale_x = self.view_rect.width() / self.view_data_bounds.width();
        self.view_data_bounds.min_x + (pixel_x - self.view_rect.min_x) / scale_x
    }

    pub fn set_bounds(&mut self, in_bounds: &Rect) {
        if in_bounds.min_x < in_bounds.max_x {
            self.view_data_bounds = self.series.iter()
                .filter(|(_, s)| s.visible)
                .fold(Rect::new(), |acc, (_, s)| acc.union(&s.get_bounds(in_bounds)));
            for s in self.series.iter_mut() {
                s.1.update_view_data_bounds(&self.view_data_bounds);
            }
        }
    }

    pub fn show_range(&mut self, start: f64, end: f64) {
        self.range_to_show = Some((start, end));
    }


    pub(crate) fn draw(&self, cr: &Context, (pointer_x, pointer_y): (f64, f64)) {
        if self.view_data_bounds.width() <= 0. || self.view_data_bounds.height() <= 0. {
            return;
        }
        let scale_x = self.view_rect.width() / self.view_data_bounds.width();
        let scale_y = self.view_rect.height() / self.view_data_bounds.height();

        if self.view_data_bounds.min_y < 0. && self.view_data_bounds.max_y > 0. {
            let y_zero_color = Rgb::from_rgb(10, 10, 10);
            cr.set_source_rgb(y_zero_color.red, y_zero_color.green, y_zero_color.blue);
            cr.set_line_width(0.5);
            cr.move_to(self.view_rect.min_x, self.view_rect.max_y + self.view_data_bounds.min_y * scale_y);
            cr.line_to(self.view_rect.max_x, self.view_rect.max_y + self.view_data_bounds.min_y * scale_y);
            let _ = cr.stroke();
        }

        cr.set_line_width(1.0);
        for s in self.series.iter().map(|(_,s)| s).filter(|s| s.visible && s.len() > 0) {
            cr.set_source_rgb(s.color.red, s.color.green, s.color.blue);
            if s.view_points.len() > 0 {
                let (x, y) = s.view_points[0];
                let (x, y) = (x * scale_x, y * scale_y);
                let (x, y) = ( self.view_rect.min_x + x, self.view_rect.max_y - y );
                cr.move_to(x, y);
                for (x, y) in
                    s.view_points.iter()
                        .map(|(x, y)| (*x * scale_x, *y * scale_y) )
                        .map(|(x, y)| ( self.view_rect.min_x + x, self.view_rect.max_y - y ) )
                {
                    cr.line_to(x, y);
                }
                let _ = cr.stroke();
            }
        }

        if let Some((start, end)) = self.range_to_show {
            if start > self.view_data_bounds.min_x && start < self.view_data_bounds.max_x {
                let x = self.view_rect.min_x + (start - self.view_data_bounds.min_x) * scale_x;
                let util_color = Rgb::from_rgb(80, 200, 80);
                cr.set_source_rgb(util_color.red, util_color.green, util_color.blue);
                cr.set_line_width(0.5);
                cr.move_to(x, self.view_rect.min_y);
                cr.line_to(x, self.view_rect.max_y);
                let _ = cr.stroke();
            }
            if end > self.view_data_bounds.min_x && end < self.view_data_bounds.max_x {
                let x = self.view_rect.min_x + (end - self.view_data_bounds.min_x) * scale_x;
                let util_color = Rgb::from_rgb(80, 200, 80);
                cr.set_source_rgb(util_color.red, util_color.green, util_color.blue);
                cr.set_line_width(0.5);
                cr.move_to(x, self.view_rect.min_y);
                cr.line_to(x, self.view_rect.max_y);
                let _ = cr.stroke();
            }
        }

        if pointer_x > 0. && pointer_x < self.view_rect.max_x && pointer_y > 0. {
            let util_color = Rgb::from_rgb(80, 80, 80);
            cr.set_source_rgb(util_color.red, util_color.green, util_color.blue);
            cr.set_line_width(0.5);
            cr.set_dash(vec![10.].as_slice(), 1.0);
            cr.move_to(pointer_x as f64, self.view_rect.min_y);
            cr.line_to(pointer_x as f64, self.view_rect.max_y);
            let _ = cr.stroke();
            cr.set_dash(&[], 0.0);

            let x_orig = (pointer_x - self.view_rect.min_x) / scale_x + self.view_data_bounds.min_x;
            if x_orig.is_normal() {
                cr.move_to(pointer_x - 25., self.view_rect.max_y);
                let time = DateTime::from_timestamp_millis(x_orig.round() as i64).unwrap();
                _ = cr.show_text(format!("{}", time.format("%d-%m %H:%M")).as_str());
                cr.set_font_size(LABEL_FONT_SIZE);

                // Collect value labels for all visible series at the cursor, then
                // stack them vertically so they never overlap each other.
                let mut labels: Vec<(f64, String, Rgb)> = Vec::new();
                for s in self.series.iter().map(|(_,s)| s).filter(|s| s.visible && s.len() > 0) {
                    if let Some((_sx, s_y)) = s.find_closest(x_orig) {
                        let y = self.view_rect.max_y - (s_y - self.view_data_bounds.min_y) * scale_y;
                        labels.push((y, format!("{:.4}", s_y), s.color.clone()));
                    }
                }
                labels.sort_by(|a, b| a.0.total_cmp(&b.0));

                let mut next_top = f64::NEG_INFINITY;
                for (value_y, txt, color) in &labels {
                    let extents = cr.text_extents(txt.as_str()).unwrap();
                    let mut label_y = *value_y;
                    if label_y < next_top {
                        label_y = next_top;
                    }
                    next_top = label_y + extents.height() + LABEL_PADDING;

                    // Marker dot at the actual value position.
                    cr.set_source_rgb(color.red, color.green, color.blue);
                    cr.move_to(pointer_x, *value_y);
                    cr.arc(pointer_x, *value_y, 2., 0., 2. * PI);
                    _ = cr.fill();

                    // Colored label box with the value in white.
                    cr.set_source_rgb(color.red, color.green, color.blue);
                    cr.rectangle(self.view_rect.min_x, label_y - extents.height(), extents.width(), extents.height());
                    _ = cr.fill();
                    cr.set_source_rgb(1., 1., 1.);
                    cr.move_to(self.view_rect.min_x, label_y);
                    _ = cr.show_text(txt.as_str());
                }
                let _ = cr.stroke();

            }
        }

        if pointer_x > 0. && pointer_y > self.view_rect.min_y && pointer_y < self.view_rect.max_y {
            let util_color = Rgb::from_rgb(80, 80, 80);
            cr.set_source_rgb(util_color.red, util_color.green, util_color.blue);
            cr.set_line_width(0.5);
            cr.set_dash(vec![10.].as_slice(), 1.0);
            cr.move_to(self.view_rect.min_x, pointer_y);
            cr.line_to(self.view_rect.max_x, pointer_y);
            let _ = cr.stroke();
            cr.set_dash(&[], 0.0);
        }

    }
}

#[cfg(test)]
mod tests {
    use super::Pane;
    use crate::chart_settings::Rgb;
    use crate::rect::Rect;

    #[test]
    fn new_pane_is_empty() {
        let p = Pane::new(7);
        assert_eq!(p.id, 7);
        assert!(p.series_names().is_empty());
        assert!(p.series_info().is_empty());
    }

    #[test]
    fn add_series_and_names_are_sorted() {
        let mut p = Pane::new(0);
        p.add_series(2, "two", Rgb::red());
        p.add_series(1, "one", Rgb::green());
        assert_eq!(
            p.series_names(),
            vec![(1, "one".to_string()), (2, "two".to_string())]
        );
    }

    #[test]
    fn series_info_reports_visibility() {
        let mut p = Pane::new(0);
        p.add_series(1, "one", Rgb::red());
        assert_eq!(p.series_info(), vec![(1, "one".to_string(), true)]);
        p.set_series_visible(1, false);
        assert_eq!(p.series_info(), vec![(1, "one".to_string(), false)]);
    }

    #[test]
    fn add_data_points_and_reset_bounds() {
        let mut p = Pane::new(0);
        p.add_series(1, "one", Rgb::red());
        p.add_series(2, "two", Rgb::blue());
        p.add_data_point(1, 0.0, 0.0);
        p.add_data_points(1, &vec![(1.0, 5.0), (2.0, -5.0)]);
        p.add_data_point(2, 3.0, 100.0);
        p.reset_view_data_bounds();
        let b = &p.view_data_bounds;
        assert_eq!(b.min_x, 0.0);
        assert_eq!(b.max_x, 3.0);
        assert_eq!(b.min_y, -5.0);
        assert_eq!(b.max_y, 100.0);
    }

    #[test]
    fn hidden_series_excluded_from_bounds() {
        let mut p = Pane::new(0);
        p.add_series(1, "visible", Rgb::red());
        p.add_series(2, "hidden", Rgb::blue());
        p.add_data_point(1, 0.0, 0.0);
        p.add_data_point(2, 100.0, 100.0);
        p.set_series_visible(2, false);
        p.reset_view_data_bounds();
        assert_eq!(p.view_data_bounds.min_x, 0.0);
        assert_eq!(p.view_data_bounds.max_x, 0.0);
        assert_eq!(p.view_data_bounds.min_y, 0.0);
        assert_eq!(p.view_data_bounds.max_y, 0.0);
    }

    #[test]
    fn clear_resets_bounds() {
        let mut p = Pane::new(0);
        p.add_series(1, "one", Rgb::red());
        p.add_data_point(1, 1.0, 2.0);
        p.reset_view_data_bounds();
        p.clear();
        assert_eq!(p.view_data_bounds.min_x, f64::INFINITY);
        assert_eq!(p.view_data_bounds.max_x, f64::NEG_INFINITY);
    }

    #[test]
    fn contains_y_checks_view_rect() {
        let mut p = Pane::new(0);
        p.set_view_rect(Rect {
            min_x: 0.0,
            min_y: 0.0,
            max_x: 200.0,
            max_y: 100.0,
        });
        assert!(p.contains_y(0.0));
        assert!(p.contains_y(100.0));
        assert!(!p.contains_y(100.1));
        assert!(!p.contains_y(-0.1));
    }

    #[test]
    fn pixel_to_data_x_maps_view_to_data() {
        let mut p = Pane::new(0);
        p.add_series(1, "one", Rgb::red());
        p.add_data_points(1, &vec![(0.0, 0.0), (100.0, 100.0)]);
        p.reset_view_data_bounds();
        p.set_view_rect(Rect {
            min_x: 0.0,
            min_y: 0.0,
            max_x: 200.0,
            max_y: 100.0,
        });
        assert!((p.pixel_to_data_x(100.0) - 50.0).abs() < 1e-9);
        assert!((p.pixel_to_data_x(200.0) - 100.0).abs() < 1e-9);
        assert!((p.pixel_to_data_x(0.0) - 0.0).abs() < 1e-9);
    }

    #[test]
    fn set_bounds_filters_to_x_range() {
        let mut p = Pane::new(0);
        p.add_series(1, "one", Rgb::red());
        p.add_data_points(1, &vec![(0.0, 0.0), (50.0, 50.0), (100.0, 100.0)]);
        let in_bounds = Rect {
            min_x: 25.0,
            max_x: 75.0,
            min_y: 0.0,
            max_y: 0.0,
        };
        p.set_bounds(&in_bounds);
        assert_eq!(p.view_data_bounds.min_x, 50.0);
        assert_eq!(p.view_data_bounds.max_x, 50.0);
        assert_eq!(p.view_data_bounds.min_y, 50.0);
        assert_eq!(p.view_data_bounds.max_y, 50.0);
    }
}
