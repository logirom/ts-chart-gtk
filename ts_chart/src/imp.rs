use std::{cell::RefCell, collections::HashMap, rc::Rc};

use cairo::Context;
use gio::glib::clone;
use gtk::{DrawingArea, EventControllerScrollFlags, glib, prelude::*, subclass::prelude::*};


use crate::{chart_settings::{Rgb, ChartSettings}, pane::Pane, rect::Rect};

pub struct Chart {
    drawing_area: DrawingArea,
    panes: Rc<RefCell<Vec<Rc<RefCell<Pane>>>>>,
    series_to_pane: Rc<RefCell<HashMap<u32, u32>>>,
    settings: Rc<RefCell<ChartSettings>>,
    pointer: Rc<RefCell<(f64, f64)>>,
    selection: Rc<RefCell<Option<(f64, f64)>>>,
}

impl Chart {
    pub fn new () -> Self {
        Chart{
            drawing_area: DrawingArea::new(),
            panes: Rc::new(RefCell::new(Vec::new())),
            settings: Rc::new(RefCell::new(ChartSettings::new())),
            series_to_pane: Rc::new(RefCell::new(HashMap::new())),
            pointer: Rc::new(RefCell::new((0., 0.))),
            selection: Rc::new(RefCell::new(None)),
        }
    }

    fn get_pane(&self, id: u32) -> Option<Rc<RefCell<Pane>>>{
        self.panes.borrow().iter().find(|p| p.borrow().id == id).map(|p| p.clone())
    }

    fn get_or_add_pane(&self, id: u32) -> Rc<RefCell<Pane>>{
        if let Some(p) = self.get_pane(id) {
            p.clone()
        } else {
            let p = Rc::new(RefCell::new(Pane::new(id)));
            self.panes.borrow_mut().push(p.clone());
            p
        }
    }

    pub fn add_series(&self, id: u32, pane_id: u32, label: &str, color: Rgb) {
        let pane = self.get_or_add_pane(pane_id);
        pane.borrow_mut().add_series(id, label, color);
        let _ = self.series_to_pane.borrow_mut().insert(id, pane_id);
    }

    pub fn add_data_point(&self, series: u32, x: f64, y: f64) {
        if let Some(pane_id) = self.series_to_pane.borrow().get(&series) {
            if let Some(pane) = self.get_pane(*pane_id) {
                pane.borrow_mut().add_data_point(series, x, y);
            }
        }
    }
    pub fn add_data_points(&self, series: u32, data: &Vec<(f64, f64)>) {
        if let Some(pane_id) = self.series_to_pane.borrow().get(&series) {
            if let Some(pane) = self.get_pane(*pane_id) {
                pane.borrow_mut().add_data_points(series, data);
            }
        }
    }

    pub fn set_series_visible(&self, series: u32, visible: bool) {
        if let Some(pane_id) = self.series_to_pane.borrow().get(&series) {
            if let Some(pane) = self.get_pane(*pane_id) {
                pane.borrow_mut().set_series_visible(series, visible);
                self.drawing_area.queue_draw();
            }
        }
    }

    pub fn series_names(&self) -> Vec<(u32, String)> {
        let mut names: Vec<(u32, String)> = Vec::new();
        for pane in self.panes.borrow().iter() {
            names.extend(pane.borrow().series_names());
        }
        names.sort_by(|a, b| a.0.cmp(&b.0));
        names
    }

    pub fn series_names_for_pane(&self, pane_id: u32) -> Vec<(u32, String)> {
        if let Some(pane) = self.get_pane(pane_id) {
            pane.borrow().series_names()
        } else {
            Vec::new()
        }
    }

    pub fn clear(&self) {
        for pane in self.panes.borrow().iter() {
            pane.borrow_mut().clear();
        }
    }

    pub fn show_range(&self, start: f64, end: f64) {
        for pane in self.panes.borrow().iter() {
            pane.borrow_mut().show_range(start, end);
        }
        self.drawing_area.queue_draw();
    }

    pub fn refresh(&self) {
        for pane in self.panes.borrow().iter() {
            pane.borrow_mut().reset_view_data_bounds();
        }
        let panes = self.panes.clone();
        let settings = self.settings.clone();
        set_bounds(&*panes.borrow(), &*settings.borrow(), self.drawing_area.width(), self.drawing_area.height());
        self.drawing_area.queue_draw();
    }

    pub fn apply_settings(&self, settings: ChartSettings) {
        *self.settings.borrow_mut() = settings;
        let panes = self.panes.clone();
        let settings_cpy = self.settings.clone();
        set_bounds(&*panes.borrow(), &*settings_cpy.borrow(), self.drawing_area.width(), self.drawing_area.height());
        self.drawing_area.queue_draw();
    }

}

fn set_bounds(panes: &Vec<Rc<RefCell<Pane>>>, settings: &ChartSettings, width: i32, height: i32) {
    if !panes.is_empty() {
        let width = width as f64 - settings.padding * 2.;

        let height = height as f64 - (settings.padding * 2. * panes.len() as f64);
        let pane_height = height / panes.len() as f64;

        let mut i = 0.;
        for pane in panes.iter() {
            let draw_rect = Rect {
                min_x: settings.padding,
                min_y: settings.padding + ((pane_height + settings.padding * 2.) * i),
                max_x: settings.padding + width,
                max_y: settings.padding + ((pane_height + settings.padding * 2.) * i) + pane_height,
            };
            pane.borrow_mut().set_view_rect(draw_rect);
            i += 1.;
        }
    }
}

impl Default for Chart {
    fn default() -> Self {
        Chart::new()
    }
}

#[glib::object_subclass]
impl ObjectSubclass for Chart {
    const NAME: &'static str = "Chart";
    type Type = super::Chart;
    type ParentType = gtk::Widget;

    fn class_init(klass: &mut Self::Class) {
        klass.set_layout_manager_type::<gtk::BinLayout>();
    }
}

impl ObjectImpl for Chart {
    fn constructed(&self) {
        self.parent_constructed();
        let obj = self.obj();

        let panes = self.panes.clone();
        let settings_cpy = self.settings.clone();
        let pointer_cpy = self.pointer.clone();
        let selection_cpy = self.selection.clone();
        self.drawing_area.set_draw_func(move |_dr_area, cr, width, height| {
            if !panes.borrow().is_empty() {
                let num = panes.borrow().len() as f64;
                let pane_height = height as f64 / num;
                let settings = settings_cpy.borrow();
                draw_background(&settings, cr);
                let panes_derefed = panes.borrow();
                let mut y = pane_height;
                for s in panes_derefed.iter() {
                    s.borrow().draw(cr, *pointer_cpy.borrow());
                }

                let util_color = Rgb::from_rgb(50, 50, 50);
                cr.set_line_width(0.5);
                cr.set_source_rgb(util_color.red, util_color.green, util_color.blue);
                for s in panes_derefed.iter() {
                    cr.move_to(0., y);
                    cr.line_to(width as f64, y);
                    y += pane_height;
                }
                let _ = cr.stroke();

                // Draw the drag-selection rectangle on top.
                if let Some((x0, x1)) = *selection_cpy.borrow() {
                    let (x0, x1) = if x0 <= x1 { (x0, x1) } else { (x1, x0) };
                    cr.set_source_rgba(0.3, 0.5, 0.9, 0.25);
                    cr.rectangle(x0, 0., x1 - x0, height as f64);
                    let _ = cr.fill();
                }
            }
        });

        let panes = self.panes.clone();
        let settings = self.settings.clone();
        self.drawing_area.connect_resize(clone!(#[strong] panes, #[strong] settings, move |dr_area, width, height| {
            set_bounds(&*panes.borrow(), &*settings.borrow(), width, height);
        }));

        // Create the child label.
        // let label = "Hello world!";
        // let child = gtk::Label::new(Some(label));
        //self.drawing_area.set_vexpand(true);
        self.drawing_area.set_hexpand(true);
        self.drawing_area.set_size_request(300, 200);
        self.drawing_area.set_parent(&*obj);

        // Right-click context menu: list the series of the pane under the cursor.
        let panes = self.panes.clone();
        let settings = self.settings.clone();
        let chart = obj.clone();
        let gesture = gtk::GestureClick::new();
        gesture.set_button(3); // GTK button 3 = secondary (right mouse button)
        gesture.connect_pressed(move |gesture, _n_press, x, y| {
            gesture.set_state(gtk::EventSequenceState::Claimed);
            if !settings.borrow().show_context_menu {
                return;
            }
            if let Some(info) = pane_series_info_at(&*panes.borrow(), y) {
                show_series_context_menu(&chart, &info, x, y);
            }
        });
        self.drawing_area.add_controller(gesture);


        let dr_a = &self.drawing_area;
        let shift_evt = gtk::EventControllerMotion::new();
        let pointer_cpy = self.pointer.clone();
        shift_evt.connect_motion(clone!(#[weak] dr_a, move |_ecs, x, y| {
            pointer_cpy.replace((x, y));
            dr_a.queue_draw();
        }));
        obj.add_controller(shift_evt);

        let panes = self.panes.clone();
        let dr_a = &self.drawing_area;
        let zoom_scroll = gtk::EventControllerScroll::new(EventControllerScrollFlags::BOTH_AXES);
        zoom_scroll.connect_scroll(clone!(#[weak] dr_a, #[upgrade_or] glib::Propagation::Proceed, move |ecs, x, y| {
            let shift = ecs.current_event_state().contains(gtk::gdk::ModifierType::SHIFT_MASK);

            if shift {
                // Shift + scroll = horizontal pan.
                let delta = if x.abs() > y.abs() { x } else { y };
                if delta < 0. {
                    shift_left(&*panes.borrow());
                    dr_a.queue_draw();
                    return glib::Propagation::Stop;
                } else if delta > 0. {
                    shift_right(&*panes.borrow());
                    dr_a.queue_draw();
                    return glib::Propagation::Stop;
                } else {
                    return glib::Propagation::Proceed;
                }
            }

            // Normal vertical scroll = zoom.
            if y < 0. {
                zoom_in(&*panes.borrow());
                dr_a.queue_draw();
                return glib::Propagation::Stop;
            } else if y > 0. {
                zoom_out(&*panes.borrow());
                dr_a.queue_draw();
                return glib::Propagation::Stop;
            } else {
                return glib::Propagation::Proceed;
            }
        }));
        obj.add_controller(zoom_scroll);

        // Drag to select an x-range, then zoom into it on release.
        let selection_begin = self.selection.clone();
        let dr_a = &self.drawing_area;
        let gesture = gtk::GestureDrag::new();
        gesture.connect_drag_begin(clone!(#[weak] dr_a, move |_gesture, x, _y| {
            selection_begin.replace(Some((x, x)));
            dr_a.queue_draw();
        }));

        let selection_update = self.selection.clone();
        let dr_a = &self.drawing_area;
        gesture.connect_drag_update(clone!(#[weak] dr_a, move |_gesture, offset_x, _offset_y| {
            let current = *selection_update.borrow();
            if let Some((start, _)) = current {
                selection_update.replace(Some((start, start + offset_x)));
                dr_a.queue_draw();
            }
        }));

        let selection_end = self.selection.clone();
        let panes = self.panes.clone();
        let dr_a = &self.drawing_area;
        gesture.connect_drag_end(clone!(#[weak] dr_a, move |_gesture, offset_x, _offset_y| {
            let sel = selection_end.borrow_mut().take();
            if let Some((start, _)) = sel {
                let end = start + offset_x;
                if (end - start).abs() > 5. {
                    zoom_to_x_range(&*panes.borrow(), start, end);
                }
                dr_a.queue_draw();
            }
        }));

        self.drawing_area.add_controller(gesture);

        // Triple-click resets the zoom to the full view.
        let chart_obj = obj.clone();
        let gesture = gtk::GestureClick::new();
        gesture.set_button(1); // GTK button 1 = primary (left mouse button)
        gesture.connect_pressed(move |gesture, n_press, _x, _y| {
            if n_press == 3 {
                gesture.set_state(gtk::EventSequenceState::Claimed);
                chart_obj.refresh();
            }
        });
        self.drawing_area.add_controller(gesture);
    }

    fn dispose(&self) {
        self.drawing_area.unparent();
    }
}

impl WidgetImpl for Chart {}

fn draw_background(settings: &ChartSettings, cr: &Context) {
    cr.set_source_rgb(settings.bg_color.red, settings.bg_color.green, settings.bg_color.blue); // Background color
    let _ = cr.paint();
}

fn pane_series_info_at(panes: &Vec<Rc<RefCell<Pane>>>, y: f64) -> Option<Vec<(u32, String, bool)>> {
    let pane = panes.iter().find(|p| p.borrow().contains_y(y))?;
    Some(pane.borrow().series_info())
}

fn show_series_context_menu(chart: &super::Chart, info: &[(u32, String, bool)], x: f64, y: f64) {
    if info.is_empty() {
        return;
    }
    let popover = gtk::Popover::new();
    popover.set_parent(chart);
    popover.set_has_arrow(false);
    let rect = gtk::gdk::Rectangle::new(x as i32, y as i32, 1, 1);
    popover.set_pointing_to(Some(&rect));

    let vbox = gtk::Box::new(gtk::Orientation::Vertical, 0);
    for (id, label, visible) in info {
        let check = gtk::CheckButton::with_label(label);
        check.set_active(*visible);
        let chart = chart.clone();
        let id = *id;
        check.connect_toggled(move |check| {
            chart.set_series_visible(id, check.is_active());
        });
        vbox.append(&check);
    }
    popover.set_child(Some(&vbox));
    popover.connect_closed(|p| p.unparent());
    popover.popup();
}

fn zoom_to_x_range(panes: &Vec<Rc<RefCell<Pane>>>, x0_px: f64, x1_px: f64) {
    if panes.is_empty() {
        return;
    }
    let (x0, x1) = if x0_px <= x1_px { (x0_px, x1_px) } else { (x1_px, x0_px) };
    let min_x = panes[0].borrow().pixel_to_data_x(x0);
    let max_x = panes[0].borrow().pixel_to_data_x(x1);
    if min_x >= max_x {
        return;
    }
    // `set_bounds` re-fits y to the visible series within this x-range.
    let in_bounds = Rect {
        min_x,
        max_x,
        min_y: 0.,
        max_y: 0.,
    };
    for pane in panes.iter() {
        pane.borrow_mut().set_bounds(&in_bounds);
    }
}

fn zoom_in(panes: &Vec<Rc<RefCell<Pane>>>) {
    let union = panes.iter().fold(Rect::new(), |acc, p| p.borrow().view_data_bounds.union(&acc));
    let step = (union.width() / 100.).round() * 5.;
    let in_bounds = Rect {
        min_x: union.min_x + step,
        max_x: union.max_x - step,
        ..union
    };
    for pane in panes.iter() {
        pane.borrow_mut().set_bounds(&in_bounds);
    }
}

fn zoom_out(panes: &Vec<Rc<RefCell<Pane>>>) {
    let union = panes.iter().fold(Rect::new(), |acc, p| p.borrow().view_data_bounds.union(&acc));
    let step = (union.width() / 100.).round() * 5.;
    let in_bounds = Rect {
        min_x: union.min_x - step,
        max_x: union.max_x + step,
        ..union
    };
    for pane in panes.iter() {
        pane.borrow_mut().set_bounds(&in_bounds);
    }
}

fn shift_left(panes: &Vec<Rc<RefCell<Pane>>>) {
    let union = panes.iter().fold(Rect::new(), |acc, p| p.borrow().view_data_bounds.union(&acc));
    let step = (union.width() / 100.).round() * 5.;
    let in_bounds = Rect {
        min_x: union.min_x - step,
        max_x: union.max_x - step,
        ..union
    };
    for pane in panes.iter() {
        pane.borrow_mut().set_bounds(&in_bounds);
    }
}

fn shift_right(panes: &Vec<Rc<RefCell<Pane>>>) {
    let union = panes.iter().fold(Rect::new(), |acc, p| p.borrow().view_data_bounds.union(&acc));
    let step = (union.width() / 100.).round() * 5.;
    let in_bounds = Rect {
        min_x: union.min_x + step,
        max_x: union.max_x + step,
        ..union
    };
    for pane in panes.iter() {
        pane.borrow_mut().set_bounds(&in_bounds);
    }
}
