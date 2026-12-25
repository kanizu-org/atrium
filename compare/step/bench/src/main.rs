//! Times `read_step` in Blood and plain Rust on the same made-up IFC files.

use std::fmt::Write;
use std::hint::black_box;
use std::time::Instant;

use rust_step::read_and_tally;

const SEED: u64 = 0xA11_2026_1226;
const WARMUPS: usize = 2;
const RUNS: usize = 15;

unsafe extern "C" {
    fn blood_thread_enter() -> i32;
    fn blood_thread_leave();
    fn blood_last_trap_code() -> i32;
    fn atrium_step_read(bytes: *const u8, len: usize, count: *mut u64, sum: *mut u64) -> i32;
}

/// SplitMix64.
struct Random(u64);

impl Random {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }

    /// A length written the way IFC exporters do, with up to `digits` after the point.
    fn length(&mut self, digits: u32) -> String {
        let one = 10f64.powi(digits as i32);
        let x = (self.below(100_000 * one as u64) as f64 / one) - 50_000.0;
        let text = format!("{x}");
        if text.contains('.') { text } else { text + "." }
    }

    fn guid(&mut self) -> String {
        const DIGITS: &[u8; 64] = b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz_$";
        (0..22).map(|_| char::from(DIGITS[self.below(64) as usize])).collect()
    }
}

fn file(entities: usize, mut line: impl FnMut(&mut String, usize)) -> Vec<u8> {
    let mut out = String::from(
        "ISO-10303-21;\nHEADER;\nFILE_DESCRIPTION(('ViewDefinition [CoordinationView]'),'2;1');\n\
         FILE_NAME('made-up.ifc','2026-12-26T09:00:00',(''),(''),'','','');\nFILE_SCHEMA(('IFC4'));\nENDSEC;\nDATA;\n",
    );
    for i in 1..=entities {
        write!(out, "#{i}=").unwrap();
        line(&mut out, i);
        out += ";\n";
    }
    out += "ENDSEC;\nEND-ISO-10303-21;\n";
    out.into()
}

fn files() -> Vec<(&'static str, Vec<u8>)> {
    let mut r = Random(SEED);
    let near = |r: &mut Random, i: usize| 1 + (i as u64).saturating_sub(1 + r.below(60));
    vec![
        ("points and faces", file(60_000, |out, i| {
            if i % 3 == 0 {
                let refs: Vec<String> = (0..4).map(|_| format!("#{}", near(&mut r, i))).collect();
                write!(out, "IFCPOLYLOOP(({}))", refs.join(",")).unwrap();
            } else {
                write!(out, "IFCCARTESIANPOINT(({},{},{}))", r.length(3), r.length(3), r.length(6)).unwrap();
            }
        })),
        ("one big mesh", file(4, |out, _| {
            let points: Vec<String> =
                (0..12_000).map(|_| format!("({},{},{})", r.length(4), r.length(4), r.length(4))).collect();
            write!(out, "IFCCARTESIANPOINTLIST3D(({}))", points.join(",")).unwrap();
        })),
        ("walls and properties", file(30_000, |out, i| {
            let (guid, a, b) = (r.guid(), near(&mut r, i), near(&mut r, i));
            match i % 4 {
                0 => write!(out, "IFCWALLSTANDARDCASE('{guid}',#{a},'Basic Wall:Interior - 138mm:{i}',$,'Basic Wall:Interior - 138mm',#{a},#{b},'{i}',.STANDARD.)"),
                1 => write!(out, "IFCPROPERTYSINGLEVALUE('Fire rating',$,IFCLABEL('EI {}'),$)", i % 120),
                2 => write!(out, "IFCPROPERTYSINGLEVALUE('Load bearing',$,IFCBOOLEAN(.F.),$)"),
                _ => write!(out, "IFCPROPERTYSET('{guid}',#{a},'Pset_WallCommon',$,(#{a},#{b},#{}))", near(&mut r, i)),
            }
            .unwrap();
        })),
        ("text in other scripts", file(30_000, |out, i| {
            match i % 3 {
                0 => write!(out, r"IFCPROPERTYSINGLEVALUE('\X2\968E6570\X0\',$,IFCLABEL('\X2\90E85C4B\X0\ {i} \X2\58C1306E539A3055\X0\'),$)"),
                1 => write!(out, r"IFCPROPERTYSINGLEVALUE('W\X\E4rmeschutz',$,IFCTEXT('Au\S\_enwand, 5 \S\0C, it''s fine'),$)"),
                _ => write!(out, "IFCPROPERTYSINGLEVALUE('部屋名',$,IFCLABEL('会議室 {i}'),$)"),
            }
            .unwrap();
        })),
    ]
}

fn blood(bytes: &[u8]) -> Option<(u64, u64)> {
    let (mut count, mut sum) = (0, 0);
    let code = unsafe { atrium_step_read(bytes.as_ptr(), bytes.len(), &mut count, &mut sum) };
    assert_eq!(unsafe { blood_last_trap_code() }, 0);
    (code == 0).then_some((count, sum))
}

fn main() {
    assert_eq!(unsafe { blood_thread_enter() }, 0);
    println!("seed {SEED:#x}, fastest of {RUNS} timed runs after {WARMUPS} warm-ups, one thread, versions take turns");
    println!(
        "{:<24} {:>8} {:>10} {:>10} {:>10} {:>12} {:>12} {:>11}",
        "file", "MB", "values", "Blood ms", "Rust ms", "Blood MB/s", "Rust MB/s", "Blood/Rust"
    );
    for (name, bytes) in files() {
        let answer = read_and_tally(&bytes).expect("a STEP file");
        assert_eq!(blood(&bytes), Some(answer), "{name}");
        let mut times = [const { Vec::new() }; 2];
        for run in 0..WARMUPS + RUNS {
            for turn in 0..2 {
                let which = (run + turn) % 2;
                let bytes = black_box(&bytes[..]);
                let start = Instant::now();
                let found = black_box(if which == 0 { blood(bytes) } else { read_and_tally(bytes) });
                let time = start.elapsed().as_secs_f64() * 1e3;
                assert_eq!(found, Some(answer));
                if run >= WARMUPS {
                    times[which].push(time);
                }
            }
        }
        let [b, r] = times.map(|t| t.into_iter().fold(f64::INFINITY, f64::min));
        let mb = bytes.len() as f64 / 1e6;
        println!(
            "{:<24} {:>8.2} {:>10} {:>10.2} {:>10.2} {:>12.0} {:>12.0} {:>11.2}",
            name, mb, answer.0, b, r, mb * 1e3 / b, mb * 1e3 / r, b / r
        );
    }
    unsafe { blood_thread_leave() };
}
