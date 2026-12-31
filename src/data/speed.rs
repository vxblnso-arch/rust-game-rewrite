#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct Speed {
    pub current: i32,
    pub base: i32,
}

const SPEED_GAIN_PERCENT: i32  = 25;
const SPEED_CAP_PERCENT: i32 = 250;

impl Speed {
    fn cap(&self) -> i32 {
        self.base * SPEED_CAP_PERCENT / 100;
    }

    pub fn clamp(&self) -> i32 {
        let cap: i32 = self.cap();
        if self.current > cap { cap } else { self.current }
    }

    pub fn regen(&self) {
        let gain: i32 = self.base * SPEED_GAIN_PERCENT / 100;
        if gain < 1 { gain = 1 };
        self.current += gain;
        self.clamp()        
    }

    pub fn can_afford(&self, cost: i32) -> bool {
        speed.current >= cost;
    }

    pub fn spend(&self, cost: i32) {
        self.current -= cost;
    }
}
