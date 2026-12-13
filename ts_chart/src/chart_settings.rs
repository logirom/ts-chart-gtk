
#[derive(Clone)]
pub struct Rgb {
    pub red: f64,
    pub green: f64,
    pub blue: f64,
}

impl Rgb {
    pub fn new() -> Self { Rgb{ red: 0., green: 0., blue: 0. } }

    pub fn white() -> Self { Rgb{ red: 1., green: 1., blue: 1. } }
    pub fn black() -> Self { Rgb{ red: 0., green: 0., blue: 0. } }
    pub fn red() -> Self { Rgb{ red: 1., green: 0., blue: 0. } }
    pub fn green() -> Self { Rgb{ red: 0., green: 60. / 255., blue: 0. } }
    pub fn light_blue() -> Self { Rgb{ red: 0., green: 0., blue: 125. / 255. } }
    pub fn blue() -> Self { Rgb{ red: 0., green: 0., blue: 1. } }
    pub fn dark_blue() -> Self { Rgb{ red: 0., green: 0., blue: 139. / 255. } }
    pub fn orange() -> Self { Rgb{ red: 1., green: 69. / 255., blue: 0. } }

    pub fn from_rgb(red: u32, green: u32, blue: u32) -> Self{
        Rgb{ red: red as f64 / 255., green: green as f64 / 255., blue: blue as f64 / 255.}
    }
}

impl Default for Rgb {
    fn default() -> Self { Rgb::new() }
}

/// Appearance and interaction settings for a [`Chart`](crate::Chart).
///
/// Controls the chart's background color, the padding around its series, and
/// whether the right-click context menu (used to toggle series visibility) is
/// enabled.
///
/// # Example
///
/// ```
/// use ts_chart::chart_settings::{ChartSettings, Rgb};
///
/// let mut settings = ChartSettings::new();
/// settings.bg_color = Rgb::from_rgb(240, 240, 240);
/// settings.padding = 20.0;
/// settings.show_context_menu = true;
/// ```
#[derive(Clone)]
pub struct ChartSettings {
    /// Background color of the chart's drawing area.
    pub bg_color: Rgb,
    /// Padding, in pixels, between the chart's edges and the plotted series.
    pub padding: f64,
    /// Whether the right-click context menu for toggling series visibility is enabled.
    pub show_context_menu: bool,
}

impl ChartSettings {
    /// Creates the default chart settings.
    ///
    /// Defaults to a white background, `10.0` pixels of padding, and the
    /// context menu disabled. Equivalent to [`ChartSettings::default()`].
    pub fn new() -> Self {
        ChartSettings {
            bg_color: Rgb::from_rgb(255, 255, 255),
            padding: 10.,
            show_context_menu: false,
        }
    }
}

impl Default for ChartSettings {
    fn default() -> Self { ChartSettings::new() }
}

#[cfg(test)]
mod tests {
    use super::{ChartSettings, Rgb};

    #[test]
    fn from_rgb_scales_to_unit_interval() {
        let c = Rgb::from_rgb(255, 128, 0);
        assert_eq!(c.red, 1.0);
        assert!((c.green - 128.0 / 255.0).abs() < 1e-9);
        assert_eq!(c.blue, 0.0);
    }

    #[test]
    fn named_colors_are_correct() {
        assert_eq!(Rgb::black().red, 0.0);
        assert_eq!(Rgb::black().green, 0.0);
        assert_eq!(Rgb::black().blue, 0.0);
        assert_eq!(Rgb::white().red, 1.0);
        assert_eq!(Rgb::white().green, 1.0);
        assert_eq!(Rgb::white().blue, 1.0);
        assert_eq!(Rgb::blue().blue, 1.0);
    }

    #[test]
    fn chart_settings_defaults() {
        let s = ChartSettings::default();
        assert_eq!(s.bg_color.red, 1.0);
        assert_eq!(s.bg_color.green, 1.0);
        assert_eq!(s.bg_color.blue, 1.0);
        assert_eq!(s.padding, 10.0);
        assert!(!s.show_context_menu);
    }
}
