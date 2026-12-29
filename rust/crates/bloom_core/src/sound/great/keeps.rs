//! Keeping step. The house has a clock, by which its machines strike; the sound card has another, by which a tape runs; and they do not agree, nor does anybody ask them to.
//!
//! What is heard is made ahead, half a beat at a time. So whoever asks for the next half beat has to know when it will be heard, and which beat it will be in the house by then. If it comes a hair too early or too late it is made that much
//! longer or shorter ([`Keeps::next`]), never by so much that anybody would hear it. If the two have come apart (somebody has slept, a picture has taken a second, the world has stood still) nobody runs after the
//! beat: there is nothing until the next bar, and with that everybody comes in.

use super::strands::RATE;

/// From here on they have come apart, seconds.
const APART: f64 = 0.30;
/// So far beside the beat nobody hears, seconds.
const HAIR: f64 = 0.010;

/// What is to be made next.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Next {
    /// the half beat of that number, so many values long
    Half(u64, usize),
    /// nothing: what still sounds dies away. And is it no use to ask again before some time has gone by?
    Rest(usize, bool),
}
#[derive(Clone, Debug)]
pub struct Keeps {
    /// which half beat is next
    next: u64,
    /// it has to wait for a bar
    waits: bool,
    /// by how much it has been too early of late, seconds
    off: f64,
    /// how long a beat is, and for how many half beats it has been that
    beat: u32,
    steady: u32,
    /// how often it has had to break off
    pub broke: u32,
}
impl Default for Keeps {
    fn default() -> Keeps {
        Keeps { next: 0, waits: true, off: 0.0, beat: 0, steady: 99, broke: 0 }
    }
}
impl Keeps {
    /// It begins, or begins anew: with the next bar.
    pub fn begins(&mut self) {
        (self.waits, self.off) = (true, 0.0);
    }
    /// The half beat that comes next; and by how much it has been beside the beat of late (above nought: too early).
    pub fn at(&self) -> (u64, f64) {
        (self.next, self.off)
    }
    /// What is to be made now. `there`: which beat it is in the house at this moment (nothing: there is none that has a clock, and one goes by one's own); `pace`: how fast that clock goes against ours; `beat`: how long a beat is by it, thousandths
    /// of a second; `ahead`: in so many seconds one will hear what is made now.
    pub fn next(&mut self, there: Option<f64>, pace: f64, beat: u32, ahead: f64) -> Next {
        let secs = beat as f64 / 1000.0;
        let half = secs * RATE as f64 * 0.5;
        (self.steady, self.beat) = (if beat == self.beat || self.beat == 0 { self.steady.saturating_add(1) } else { 0 }, beat);
        let own = self.next as f64 * 0.5;
        let Some(now) = there else {
            self.waits = false;
            self.next += 1;
            return Next::Half(self.next - 1, half as usize);
        };
        let then = now + ahead * pace / secs;
        let off = (own - then) * secs;
        if self.waits || off.abs() > APART {
            // (somebody sleeps, and the clock runs, or it stands: nobody can play to that)
            if !(0.5..1.6).contains(&pace) { return Next::Rest((RATE * 0.2) as usize, true); }
            self.broke += !self.waits as u32;
            // (with the next bar that is not just about to begin)
            let bar = ((then + 0.12) / 2.0).ceil().max(0.0) * 2.0;
            (self.next, self.waits, self.off) = ((bar * 2.0) as u64, false, 0.0);
            return Next::Rest(((bar - then) * secs * RATE as f64).max(1.0) as usize, false);
        }
        self.off += (off - self.off) * 0.22;
        // (four thousandths are seven hundredths of a semitone. While somebody is at the wheel everything is drawn about anyway, and then it may be ten times as much)
        let most = half * if self.steady < 16 { 0.04 } else { 0.004 };
        let by = if self.off.abs() > HAIR { (self.off * RATE as f64 * 0.5).clamp(-most, most) } else { 0.0 };
        self.off -= by / RATE as f64;
        self.next += 1;
        Next::Half(self.next - 1, (half + by).round() as usize)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rng::Rng;

    /// A house, a sound card and somebody who draws pictures, each with a clock of its own; what is asked for lies on the tape until it is heard. What comes out: when each half beat was heard, and by how much it was beside the beat of the house (seconds).
    struct Room {
        r: Rng,
        k: Keeps,
        /// real time; the beat of the house; how long a beat is; how fast its clock goes
        t: f64,
        house: f64,
        beat: u32,
        pace: f64,
        /// what is on the tape: from which value on, and which half beat; how many values there are, and how many have been heard
        tape: Vec<(f64, u64)>,
        laid: f64,
        heard: f64,
        /// the sound card runs a little fast
        card: f64,
        said: Vec<(f64, f64)>,
    }
    impl Room {
        fn new(card: f64) -> Room {
            Room { r: Rng::new(4), k: Keeps::default(), t: 0.0, house: 1000.3, beat: 1165, pace: 1.0, tape: vec![], laid: 0.0, heard: 0.0, card, said: vec![] }
        }
        fn goes(&mut self, secs: f64, held: bool) {
            let end = self.t + secs;
            while self.t < end {
                // (most pictures take a sixtieth of a second, and now and then one takes a fifth)
                let dt = if self.r.chance(0.01) { 0.2 } else { 0.016 };
                let from = self.heard;
                if !held { self.heard = (self.heard + dt * RATE as f64 * self.card).min(self.laid); }
                for q in self.tape.iter().filter(|q| q.0 > from && q.0 <= self.heard) {
                    // (when within that picture it was heard, and which beat it was then)
                    let u = (q.0 - from) / (dt * RATE as f64 * self.card);
                    let beat = self.house + u * dt * self.pace * 1000.0 / self.beat as f64;
                    self.said.push((self.t + u * dt, (q.1 as f64 * 0.5 - beat) * self.beat as f64 / 1000.0));
                }
                let h = self.heard;
                self.tape.retain(|q| q.0 > h);
                self.t += dt;
                self.house += dt * self.pace * 1000.0 / self.beat as f64;
                if held { continue; }
                while self.laid - self.heard < 0.75 * RATE as f64 {
                    // (as one sees the clock of the house it goes a little unevenly)
                    let seen = self.house + self.r.range(-0.006, 0.006) as f64;
                    match self.k.next(Some(seen), self.pace, self.beat, (self.laid - self.heard) / RATE as f64) {
                        Next::Half(n, long) => { self.tape.push((self.laid, n)); self.laid += long as f64; }
                        Next::Rest(long, enough) => { self.laid += long as f64; if enough { break; } }
                    }
                }
            }
        }
        /// The farthest it has been beside the beat since then.
        fn worst(&self, since: f64) -> f64 {
            self.said.iter().filter(|q| q.0 >= since).map(|q| q.1.abs()).fold(0.0, f64::max)
        }
    }

    /// Ten minutes, with a sound card that runs a thousandth too fast, or too slow: every half beat is heard on the beat, and nothing is ever broken off.
    #[test]
    fn it_stays_on_the_beat() {
        for card in [1.001, 0.999, 1.0] {
            let mut m = Room::new(card);
            m.goes(600.0, false);
            assert!(m.said.len() > 1000 && m.worst(20.0) < 0.035, "{} half beats, up to {:.3} s beside it", m.said.len(), m.worst(20.0));
            assert_eq!(m.k.broke, 0);
        }
    }
    /// Somebody is at the wheel, to and fro: within ten seconds it has it again, and it does not break off for that.
    #[test]
    fn it_follows_the_wheel() {
        let mut m = Room::new(1.0005);
        m.goes(30.0, false);
        for beat in [1100, 1165, 1240, 1165] { m.beat = beat; m.goes(25.0, false); let since = m.t - 12.0; assert!(m.worst(since) < 0.04, "at {beat}: {:.3} s beside it", m.worst(since)); }
        assert!(m.k.broke <= 1, "it broke off {} times", m.k.broke);
    }
    /// The world stands still for a minute: so does the tape, and it goes on where it was. Somebody sleeps through a night: it breaks off, and comes in again with a bar, on the beat.
    #[test]
    fn it_waits_for_the_world() {
        let mut m = Room::new(1.0);
        m.goes(30.0, false);
        let pace = std::mem::replace(&mut m.pace, 0.0);
        m.goes(60.0, true);
        m.pace = pace;
        let since = m.t;
        m.goes(20.0, false);
        assert!(m.k.broke == 0 && m.worst(since) < 0.04, "{:.3}", m.worst(since));
        m.pace = 24.0;
        m.goes(8.0, false);
        m.pace = 1.0;
        m.said.clear();
        m.goes(20.0, false);
        let first = m.said.iter().find(|q| q.1.abs() < 0.05).expect("it comes in again");
        assert!(first.0 < m.t - 14.0, "not before {:.1} s", first.0 - (m.t - 20.0));
        assert!(m.worst(m.t - 12.0) < 0.04, "{:.3}", m.worst(m.t - 12.0));
    }
}
