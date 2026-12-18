use super::*;
extern "C" {
    fn ju_recall(p: *mut c_void, j: i32);
    fn ju_new() -> *mut c_void;
    fn ju_drop(p: *mut c_void);
    fn ju_newrate(p: *mut c_void, rate: f64);
    fn ju_set(p: *mut c_void, i: i32, x: f32);
    fn ju_midi(p: *mut c_void, m: *const u8);
    fn ju_song(p: *mut c_void, beat: f64, bpm: f64, playing: i32);
    fn ju_render(p: *mut c_void, l: *mut f32, r: *mut f32, n: i32);
}
pub struct Voice {
    p: *mut c_void,
    pub last: [f64; N],
    rate: f64,
    beat: f64,
    bpm: f64,
    playing: bool,
}
impl Voice {
    pub fn new() -> Self {
        Self {
            p: unsafe { ju_new() },
            last: [-1.; N],
            rate: 44100.,
            beat: 0.,
            bpm: 0.,
            playing: false,
        }
    }
    pub fn rate(&mut self, rate: f64) {
        self.rate = rate;
        self.last = [-1.; N];
        unsafe { ju_newrate(self.p, rate) }
    }
    pub fn midi(&mut self, m: &[u8; 3]) {
        unsafe { ju_midi(self.p, m.as_ptr()) }
    }
    pub fn set(&mut self, i: usize, x: f64) {
        unsafe { ju_set(self.p, i as i32, x as f32) }
    }
    pub fn recall(&mut self, program: usize) {
        unsafe { ju_recall(self.p, program as i32) }
    }
    pub fn context(&mut self, c: Option<&ProcessContext>) {
        self.bpm = 0.;
        self.playing = false;
        if let Some(c) = c {
            if c.state & 1536 == 1536 && c.tempo.is_finite() && c.projectTimeMusic.is_finite() {
                self.beat = c.projectTimeMusic;
                self.bpm = c.tempo;
                self.playing = c.state & 2 != 0;
            }
        }
    }
    pub fn render(&mut self, l: &mut [f32], r: &mut [f32]) {
        for (a, b) in l.chunks_mut(128).zip(r.chunks_mut(128)) {
            unsafe {
                ju_song(self.p, self.beat, self.bpm, self.playing as i32);
                ju_render(self.p, a.as_mut_ptr(), b.as_mut_ptr(), a.len() as i32)
            }
            if self.playing {
                self.beat += a.len() as f64 * self.bpm / (60. * self.rate);
            }
        }
    }
}
impl Drop for Voice {
    fn drop(&mut self) {
        unsafe { ju_drop(self.p) }
    }
}
