use ratatui::layout::Size;

pub const MAP_H: i32 = 25;
pub const MAP_W: i32 = MAP_H * 4;

pub const MIN_W: u16 = 8;
pub const MIN_H: u16 = 15;

#[derive(Clone, Copy)]
pub struct Room {
    pub rx: u16,
    pub ry: u16,
    pub rw: u16,
    pub rh: u16,
    pub floor_y: u16,
    pub left: u16,
    pub right: u16,
}

impl Room {
    // две строки терминала отдаём под интерфейс: сверху и снизу
    pub fn new(size: Size) -> Self {
        let avail_h = size.height.saturating_sub(2);
        let rw = (MAP_W as u16).min(size.width);
        let rh = (MAP_H as u16).min(avail_h);
        let rx = (size.width - rw) / 2;
        let ry = 1 + (avail_h - rh) / 2;
        let left = rx + 1;
        Room {
            rx,
            ry,
            rw,
            rh,
            floor_y: (ry + rh).saturating_sub(10),
            left,
            right: (rx + rw).saturating_sub(2).max(left),
        }
    }
}