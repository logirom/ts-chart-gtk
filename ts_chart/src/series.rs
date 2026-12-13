use crate::{chart_settings::Rgb, rect::Rect};

pub(crate) struct Series {
    pub label: String,
    pub(crate) data: Vec<(f64, f64)>,
    pub(crate) view_points: Vec<(f64, f64)>,
    pub color: Rgb,
    pub(crate) visible: bool,
    origin_data_bounds: Rect,
}

impl Series {

    pub fn new(label: &str, color: Rgb) -> Self {
        Series {
            label: label.to_string(),
            data: Vec::new(),
            view_points: Vec::new(),
            origin_data_bounds: Rect::new(),
            color,
            visible: true,
        }
    }

    pub fn reserve(&mut self, capacity: usize){
        self.data.reserve(capacity);
    }


    pub fn append(&mut self, x: f64, y: f64){
        self.data.push((x, y));
        self.origin_data_bounds = Rect {
            min_x: x.min(self.origin_data_bounds.min_x),
            min_y: y.min(self.origin_data_bounds.min_y),
            max_x: x.max(self.origin_data_bounds.max_x),
            max_y: y.max(self.origin_data_bounds.max_y)
        }
    }

    pub fn clear(&mut self) {
        self.data = Vec::new();
        self.origin_data_bounds = Rect::new();
    }

    pub fn len(&self) -> usize {
        self.data.len()
    }

    pub fn get_origin_bounds(&self) -> Rect { self.origin_data_bounds.clone() }

    pub fn set_visible(&mut self, visible: bool) {
        self.visible = visible;
    }

    pub fn find_closest(&self, x: f64) -> Option<(f64, f64)> {
        if self.data.is_empty() {
            return None;
        }
        // data is sorted by x; binary search for the nearest point.
        let idx = self.data.partition_point(|p| p.0 < x);
        match idx {
            0 => Some(self.data[0]),
            _ if idx >= self.data.len() => Some(self.data[self.data.len() - 1]),
            _ => {
                let before = self.data[idx - 1];
                let after = self.data[idx];
                if (x - before.0).abs() <= (after.0 - x).abs() { Some(before) } else { Some(after) }
            }
        }
    }

    /// Index of the first point with x >= min_x.
    fn lower_bound(&self, min_x: f64) -> usize {
        self.data.partition_point(|p| p.0 < min_x)
    }

    /// Index one past the last point with x <= max_x.
    fn upper_bound(&self, max_x: f64) -> usize {
        self.data.partition_point(|p| p.0 <= max_x)
    }

    pub fn update_view_data_bounds(&mut self, bounds: &Rect) {
        let start = self.lower_bound(bounds.min_x);
        let end = self.upper_bound(bounds.max_x);
        if end > start {
            self.view_points.clear();
            self.view_points.extend(
                self.data[start..end].iter().map(|(x, y)| ((*x - bounds.min_x), (*y - bounds.min_y)))
            );
        }
    }

    pub fn get_bounds(&self, bounds: &Rect) -> Rect {
        let start = self.lower_bound(bounds.min_x);
        let end = self.upper_bound(bounds.max_x);
        let mut rect = Rect::new();
        if start < end {
            for (x, y) in self.data[start..end].iter() {
                rect = rect.add_point(*x, *y);
            }
        }
        rect
    }
}

#[cfg(test)]
mod tests {
    use super::Series;
    use crate::chart_settings::Rgb;
    use crate::rect::Rect;

    #[test]
    fn new_series_is_empty() {
        let s = Series::new("label", Rgb::red());
        assert_eq!(s.len(), 0);
        assert_eq!(s.label, "label");
    }

    #[test]
    fn append_tracks_len_and_origin_bounds() {
        let mut s = Series::new("a", Rgb::red());
        s.append(1.0, 10.0);
        s.append(2.0, 20.0);
        s.append(3.0, -5.0);
        assert_eq!(s.len(), 3);
        let b = s.get_origin_bounds();
        assert_eq!(b.min_x, 1.0);
        assert_eq!(b.max_x, 3.0);
        assert_eq!(b.min_y, -5.0);
        assert_eq!(b.max_y, 20.0);
    }

    #[test]
    fn reserve_then_append() {
        let mut s = Series::new("a", Rgb::red());
        s.reserve(4);
        s.append(1.0, 1.0);
        s.append(2.0, 2.0);
        assert_eq!(s.len(), 2);
    }

    #[test]
    fn clear_resets_data_and_bounds() {
        let mut s = Series::new("a", Rgb::red());
        s.append(1.0, 1.0);
        s.clear();
        assert_eq!(s.len(), 0);
        let b = s.get_origin_bounds();
        assert_eq!(b.min_x, f64::INFINITY);
        assert_eq!(b.max_x, f64::NEG_INFINITY);
    }

    #[test]
    fn find_closest_on_empty_returns_none() {
        let s = Series::new("a", Rgb::red());
        assert_eq!(s.find_closest(0.0), None);
    }

    #[test]
    fn find_closest_returns_nearest_point() {
        let mut s = Series::new("a", Rgb::red());
        s.append(1.0, 10.0);
        s.append(3.0, 30.0);
        s.append(5.0, 50.0);

        assert_eq!(s.find_closest(0.0), Some((1.0, 10.0)));
        assert_eq!(s.find_closest(9.0), Some((5.0, 50.0)));
        assert_eq!(s.find_closest(3.0), Some((3.0, 30.0)));
        assert_eq!(s.find_closest(2.9), Some((3.0, 30.0)));
        assert_eq!(s.find_closest(3.1), Some((3.0, 30.0)));
        assert_eq!(s.find_closest(4.0), Some((3.0, 30.0)));
    }

    #[test]
    fn get_bounds_filters_by_x_range() {
        let mut s = Series::new("a", Rgb::red());
        s.append(1.0, 1.0);
        s.append(2.0, 2.0);
        s.append(3.0, 3.0);
        s.append(4.0, 4.0);
        let range = Rect {
            min_x: 2.0,
            min_y: 0.0,
            max_x: 3.0,
            max_y: 0.0,
        };
        let b = s.get_bounds(&range);
        assert_eq!(b.min_x, 2.0);
        assert_eq!(b.max_x, 3.0);
        assert_eq!(b.min_y, 2.0);
        assert_eq!(b.max_y, 3.0);
    }

    #[test]
    fn update_view_data_bounds_translates_points() {
        let mut s = Series::new("a", Rgb::red());
        s.append(1.0, 10.0);
        s.append(2.0, 20.0);
        s.append(3.0, 30.0);
        let bounds = Rect {
            min_x: 1.0,
            min_y: 10.0,
            max_x: 3.0,
            max_y: 30.0,
        };
        s.update_view_data_bounds(&bounds);
        assert_eq!(s.view_points.len(), 3);
        assert_eq!(s.view_points[0], (0.0, 0.0));
        assert_eq!(s.view_points[2], (2.0, 20.0));
    }
}
