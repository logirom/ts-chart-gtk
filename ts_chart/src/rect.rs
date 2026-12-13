
#[derive(Clone)]
pub(crate) struct Rect {
    pub min_x: f64,
    pub min_y: f64,
    pub max_x: f64,
    pub max_y: f64,
}

impl Rect {
    pub fn new() -> Self {
        Rect {
            min_x: f64::INFINITY,
            min_y: f64::INFINITY,
            max_x: f64::NEG_INFINITY,
            max_y: f64::NEG_INFINITY,
        }
    }

    pub fn width(&self) -> f64 {
        self.max_x - self.min_x
    }

    pub fn height(&self) -> f64 {
        self.max_y - self.min_y
    }

    pub fn union(&self, other: &Rect) -> Self {
        Rect {
            min_x: self.min_x.min(other.min_x),
            min_y: self.min_y.min(other.min_y),
            max_x: self.max_x.max(other.max_x),
            max_y: self.max_y.max(other.max_y),
        }
    }

    pub fn add_point(&self, x: f64, y: f64) -> Self {
        Rect {
            min_x: self.min_x.min(x),
            min_y: self.min_y.min(y),
            max_x: self.max_x.max(x),
            max_y: self.max_y.max(y),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Rect;

    #[test]
    fn new_starts_empty() {
        let r = Rect::new();
        assert_eq!(r.min_x, f64::INFINITY);
        assert_eq!(r.min_y, f64::INFINITY);
        assert_eq!(r.max_x, f64::NEG_INFINITY);
        assert_eq!(r.max_y, f64::NEG_INFINITY);
    }

    #[test]
    fn add_point_expands_bounds() {
        let r = Rect::new()
            .add_point(1.0, 2.0)
            .add_point(-3.0, 4.0)
            .add_point(0.0, -1.0);
        assert_eq!(r.min_x, -3.0);
        assert_eq!(r.min_y, -1.0);
        assert_eq!(r.max_x, 1.0);
        assert_eq!(r.max_y, 4.0);
    }

    #[test]
    fn width_and_height() {
        let r = Rect {
            min_x: 1.0,
            min_y: 2.0,
            max_x: 5.0,
            max_y: 10.0,
        };
        assert_eq!(r.width(), 4.0);
        assert_eq!(r.height(), 8.0);
    }

    #[test]
    fn union_combines_bounds() {
        let a = Rect {
            min_x: 0.0,
            min_y: 0.0,
            max_x: 2.0,
            max_y: 2.0,
        };
        let b = Rect {
            min_x: 1.0,
            min_y: -1.0,
            max_x: 3.0,
            max_y: 1.0,
        };
        let u = a.union(&b);
        assert_eq!(u.min_x, 0.0);
        assert_eq!(u.min_y, -1.0);
        assert_eq!(u.max_x, 3.0);
        assert_eq!(u.max_y, 2.0);
    }
}
