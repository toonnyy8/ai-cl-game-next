//! The shell key's `.au` files (tools/port/oracle/stubs-draw.c's header is the format): the mixer's call stream and mixed PCM per
//! keyed frame, read for the tests and `duel-tools draw`.
use super::mix::Call;

/// One keyed frame: its number, the calls made since the previous frame, and the mixed frames (interleaved L R).
pub struct AuFrame {
    pub frame: u32,
    pub calls: Vec<Call>,
    pub pcm: Vec<f32>,
}

/// A `.au` file: the load table (slot, samples) and the keyed frames.
pub struct Au {
    pub loads: Vec<(i32, i32)>,
    pub frames: Vec<AuFrame>,
}

struct Cur<'a> {
    b: &'a [u8],
    o: usize,
}

impl Cur<'_> {
    fn take<const N: usize>(&mut self) -> Result<[u8; N], String> {
        let v = self.b.get(self.o..self.o + N).ok_or(format!("truncated at {}", self.o))?;
        self.o += N;
        Ok(v.try_into().unwrap())
    }
    fn u(&mut self) -> Result<u32, String> {
        self.take().map(u32::from_le_bytes)
    }
    fn i(&mut self) -> Result<i32, String> {
        self.take().map(i32::from_le_bytes)
    }
    fn f(&mut self) -> Result<f32, String> {
        self.take().map(f32::from_le_bytes)
    }
}

/// Read PATH (`"SDAU1\0\0\0"`, rate, chunk, loads, frames, the load table, then the keyed frames).
pub fn read_au(path: &str) -> Result<Au, String> {
    let b = std::fs::read(path).map_err(|e| format!("{path}: {e}"))?;
    if b.get(..8) != Some(b"SDAU1\0\0\0".as_slice()) {
        return Err(format!("{path}: not an .au"));
    }
    read(&mut Cur { b: &b, o: 8 }).map_err(|m| format!("{path}: {m}"))
}

fn read(c: &mut Cur) -> Result<Au, String> {
    let (_rate, _chunk, nl, nf) = (c.u()?, c.u()?, c.u()?, c.u()?);
    let mut au = Au { loads: Vec::with_capacity(nl as usize), frames: Vec::with_capacity(nf as usize) };
    for _ in 0..nl {
        au.loads.push((c.i()?, c.i()?));
    }
    for _ in 0..nf {
        let (frame, nc) = (c.u()?, c.u()?);
        let mut calls = Vec::with_capacity(nc as usize);
        for _ in 0..nc {
            calls.push(match c.take::<1>()?[0] {
                1 => Call::Play { slot: c.i()?, gain: c.f()?, pan: c.f()?, pitch: c.f()?, looped: c.i()?, bus: c.i()?, id: c.i()? },
                2 => Call::Stop { id: c.i()?, fade: c.i()? },
                3 => Call::Gain { id: c.i()?, g: c.f()? },
                4 => Call::Volume { bus: c.i()?, v: c.f()? },
                5 => Call::Load { slot: c.i()?, n: c.i()? },
                op => return Err(format!("frame {frame}: op {op}")),
            });
        }
        let n = c.u()? as usize;
        let mut pcm = Vec::with_capacity(2 * n);
        for _ in 0..2 * n {
            pcm.push(c.f()?);
        }
        au.frames.push(AuFrame { frame, calls, pcm });
    }
    Ok(au)
}

/// A call as bits (floats by their bits, so the comparison is exact and a NaN equals itself).
fn bits(c: &Call) -> [u32; 8] {
    let b = |x: f32| x.to_bits();
    let i = |x: i32| x as u32;
    match *c {
        Call::Play { slot, gain, pan, pitch, looped, bus, id } => [1, i(slot), b(gain), b(pan), b(pitch), i(looped), i(bus), i(id)],
        Call::Stop { id, fade } => [2, i(id), i(fade), 0, 0, 0, 0, 0],
        Call::Gain { id, g } => [3, i(id), b(g), 0, 0, 0, 0, 0],
        Call::Volume { bus, v } => [4, i(bus), b(v), 0, 0, 0, 0, 0],
        Call::Load { slot, n } => [5, i(slot), i(n), 0, 0, 0, 0, 0],
    }
}

/// The calls equal bit for bit. The loads of slots past the key's bank (`bank::KEY_SLOTS`: DUEL_HITFEEL's thuds) are not the key's to
/// compare and are left out on both sides; every other call counts.
pub fn same_calls(a: &[Call], b: &[Call]) -> bool {
    let keyed = |c: &&Call| !matches!(**c, Call::Load { slot, .. } if slot as usize >= super::bank::KEY_SLOTS);
    a.iter().filter(keyed).map(bits).eq(b.iter().filter(keyed).map(bits))
}

/// The audio rule's frame count for a frame of RAW_DT seconds: `lround((double)raw_dt * 48000)`.
pub fn rule_frames(raw_dt: f32) -> usize {
    (raw_dt as f64 * 48000.0).round() as usize
}
