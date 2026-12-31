use fastrand::i32;

pub fn roll_percent(percent: u8) -> bool {
    fastrand::u8(0..100) < percent
}
