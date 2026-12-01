#[derive(Clone, Copy, PartialEq)]
pub enum Binding {
    Up,
    Down,
    Left,
    Right,
    A,
    B,
    Select,
    Start,
}

impl Binding {
    pub const ALL: [Binding; 8] = [
        Binding::Up,
        Binding::Down,
        Binding::Left,
        Binding::Right,
        Binding::A,
        Binding::B,
        Binding::Select,
        Binding::Start,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Binding::Up => "Up",
            Binding::Down => "Down",
            Binding::Left => "Left",
            Binding::Right => "Right",
            Binding::A => "A",
            Binding::B => "B",
            Binding::Select => "Select",
            Binding::Start => "Start",
        }
    }
}
