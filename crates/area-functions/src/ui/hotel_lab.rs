//! Lab `fn-hotel` (Notes §5.3, pp. 115-117, Ex 5.3.0.2 and 5.3.0.3): Hilbert's hotel with a full
//! row of rooms, and the table of alpha with converters n -> alpha(n) and z -> alpha^-1(z).
//! All mathematics is in `crate::engine::hotel`; this file only parses, formats and draws.

use dm_ui_kit::{LabFrame, RichText, WhyPanel};
use leptos::prelude::*;

use crate::content::s5_3::{section, LAB_HOTEL};
use crate::engine::hotel::{alpha, alpha_inv, double, newcomer_room, shift_one, LIMIT};

/// Rooms drawn in the picture.
const ROOMS: u64 = 20;
/// At most this many moves are remembered. Past it the picture starts afresh (and the guest
/// names g1, g2, ... restart), so keep it far beyond what anyone presses by hand.
const MAX_MOVES: usize = 10_000;

/// What one move did: `false` = "one new guest" (n -> n+1), `true` = "a busload" (n -> 2n).
#[derive(Debug, Clone, Copy, PartialEq)]
struct Move {
    busload: bool,
    /// Have the newcomers already been given their rooms?
    seated: bool,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Occ {
    Free,
    /// A newcomer of some move.
    New,
    /// The original guest who started in this room.
    Old(u64),
}

/// Who is in room `r >= 1` after the moves (working backwards through them).
fn occupant(moves: &[Move], r: u64) -> Occ {
    let mut r = r.max(1);
    for m in moves.iter().rev() {
        if m.busload {
            if r % 2 == 1 {
                return if m.seated { Occ::New } else { Occ::Free };
            }
            r /= 2;
        } else {
            if r == 1 {
                return if m.seated { Occ::New } else { Occ::Free };
            }
            r -= 1;
        }
    }
    Occ::Old(r)
}

/// The "Free rooms" sentence.
fn free_text(moves: &[Move]) -> String {
    match moves.last() {
        Some(Move {
            busload: true,
            seated: false,
        }) => "Free rooms: 1, 3, 5, 7, …".to_string(),
        Some(Move {
            busload: false,
            seated: false,
        }) => "Free rooms: 1".to_string(),
        _ => "Free rooms: none".to_string(),
    }
}

/// The sentence describing the last move.
fn move_text(moves: &[Move]) -> String {
    match moves.last() {
        None => "Every room is occupied. Try one of the buttons.".to_string(),
        Some(m) => {
            let rule = if m.busload {
                let ex = double(20).unwrap_or(0);
                format!(
                    "Busload: the guest in room n moves to room 2n (room 20 moves to room {ex})."
                )
            } else {
                let ex = shift_one(20).unwrap_or(0);
                format!("One new guest: the guest in room n moves to room n + 1 (room 20 moves to room {ex}).")
            };
            if m.seated {
                let seat = if m.busload {
                    let k = newcomer_room(3).unwrap_or(0);
                    format!(" The newcomers took the free rooms (our choice: newcomer k gets room 2k − 1, so newcomer 3 gets room {k}).")
                } else {
                    " The newcomer took room 1.".to_string()
                };
                format!("{rule}{seat} Every room is occupied again.")
            } else {
                rule
            }
        }
    }
}

fn parse_nat(s: &str) -> Result<u64, String> {
    match s.trim().parse::<u64>() {
        Ok(v) if v <= LIMIT => Ok(v),
        _ => Err(format!(
            "n: enter a whole number from 0 to {LIMIT} (no sign)."
        )),
    }
}

fn parse_int(s: &str) -> Result<i64, String> {
    let t = s.trim().replace('−', "-");
    match t.parse::<i64>() {
        Ok(v) if v.unsigned_abs() <= LIMIT => Ok(v),
        _ => Err(format!("z: enter a whole number from -{LIMIT} to {LIMIT}.")),
    }
}

/// Text for the converter n -> alpha(n).
fn alpha_text(s: &str) -> Result<String, String> {
    let n = parse_nat(s)?;
    alpha(n)
        .map(|v| format!("α({n}) = {v}"))
        .ok_or_else(|| "That number is out of range.".to_string())
}

/// Text for the converter z -> alpha^-1(z).
fn inv_text(s: &str) -> Result<String, String> {
    let z = parse_int(s)?;
    alpha_inv(z)
        .map(|n| format!("α⁻¹({z}) = {n}"))
        .ok_or_else(|| "That number is out of range.".to_string())
}

fn push_move(moves: &mut Vec<Move>, busload: bool) {
    // A new move first seats any waiting newcomers, so that the picture stays honest.
    if let Some(last) = moves.last_mut() {
        last.seated = true;
    }
    if moves.len() >= MAX_MOVES {
        moves.remove(0);
        // Dropping the oldest move would change the picture; start afresh instead.
        moves.clear();
    }
    moves.push(Move {
        busload,
        seated: false,
    });
}

#[component]
pub fn HotelLab() -> impl IntoView {
    let moves = RwSignal::new(Vec::<Move>::new());
    let n_in = RwSignal::new(String::from("5"));
    let z_in = RwSignal::new(String::from("-3"));

    let info = section()
        .labs
        .into_iter()
        .find(|l| l.id == LAB_HOTEL)
        .unwrap_or(dm_kit::LabInfo {
            id: LAB_HOTEL,
            title: "Hilbert's hotel",
            description: "",
        });

    let one = move || moves.update(|m| push_move(m, false));
    let bus = move || moves.update(|m| push_move(m, true));
    let seat = move || {
        moves.update(|m| {
            if let Some(last) = m.last_mut() {
                last.seated = true;
            }
        })
    };
    let reset = move || moves.set(Vec::new());

    let rooms = move || {
        let ms = moves.get();
        (1..=ROOMS)
            .map(|r| {
                let occ = occupant(&ms, r);
                let (label, kind, style) = match occ {
                    Occ::Free => (
                        "free".to_string(),
                        "free",
                        "background:var(--warm-soft);color:var(--ink);border:1px dashed var(--warm);",
                    ),
                    Occ::New => (
                        "new".to_string(),
                        "new",
                        "background:var(--accent-soft);color:var(--ink);",
                    ),
                    Occ::Old(g) => (format!("g{g}"), "old", ""),
                };
                view! {
                    <li data-testid="hotel-room" data-room=r.to_string() data-kind=kind
                        style=format!("list-style:none;text-align:center;padding:4px 6px;min-width:3em;border:1px solid var(--line);{style}")>
                        <div style="font-size:0.75em">{r}</div>
                        <div>{label}</div>
                    </li>
                }
            })
            .collect_view()
    };

    let table = (0..10u64)
        .map(|n| {
            let v = alpha(n).map(|v| v.to_string()).unwrap_or_default();
            view! { <tr><td>{n}</td><td>{v}</td></tr> }
        })
        .collect_view();

    view! {
        <LabFrame info=info>
            <div class="controls">
                <button type="button" data-testid="hotel-one" on:click=move |_| one()>"One new guest"</button>
                <button type="button" data-testid="hotel-bus" on:click=move |_| bus()>"A busload (infinitely many)"</button>
                <button type="button" data-testid="hotel-seat" on:click=move |_| seat()>"Seat the newcomers"</button>
                <button type="button" data-testid="hotel-reset" on:click=move |_| reset()>"Start over"</button>
            </div>
            <p class="lab-note">"Click the rooms, then press 1 (one new guest), 2 (a busload), S (seat the newcomers) or R (reset). Rooms 1 to 20 are drawn; the hotel goes on forever. g5 is the guest who started in room 5."</p>
            <div data-testid="hotel-keys" tabindex="0" role="group" aria-label="Hotel rooms (keys 1, 2, S, R)"
                on:keydown=move |ev: leptos::ev::KeyboardEvent| {
                    // Leave browser shortcuts (Cmd+R, Alt+Left, ...) alone.
                    if ev.ctrl_key() || ev.meta_key() || ev.alt_key() { return; }
                    match ev.key().as_str() {
                        "1" => { ev.prevent_default(); one(); }
                        "2" => { ev.prevent_default(); bus(); }
                        "s" | "S" => { ev.prevent_default(); seat(); }
                        "r" | "R" => { ev.prevent_default(); reset(); }
                        _ => {}
                    }
                }>
                <ul data-testid="hotel-rooms" style="display:flex;flex-wrap:wrap;gap:4px;padding:0;margin:8px 0">
                    {rooms}
                </ul>
            </div>
            <p class="verdict" data-testid="hotel-free" role="status" aria-live="polite">
                {move || free_text(&moves.get())}
            </p>
            <p class="lab-note" data-testid="hotel-status">{move || move_text(&moves.get())}</p>

            <h4>"The bijection α from ℕ to ℤ"</h4>
            <table data-testid="alpha-table" style="border-collapse:collapse;margin:8px 0">
                <thead><tr><th scope="col">"n"</th><th scope="col">"α(n)"</th></tr></thead>
                <tbody>{table}</tbody>
            </table>
            <div class="controls" role="group" aria-label="Converter n to alpha">
                <label class="field"><span>"n"</span>
                    <input id="al-n" data-testid="al-n" type="text" inputmode="numeric" autocomplete="off"
                        prop:value=move || n_in.get()
                        on:input=move |ev| n_in.set(event_target_value(&ev)) /></label>
                <p class="verdict" data-testid="al-out" role="status" aria-live="polite">
                    {move || match alpha_text(&n_in.get()) { Ok(s) | Err(s) => s }}
                </p>
            </div>
            <div class="controls" role="group" aria-label="Converter z to alpha inverse">
                <label class="field"><span>"z"</span>
                    <input id="al-z" data-testid="al-z" type="text" inputmode="numeric" autocomplete="off"
                        prop:value=move || z_in.get()
                        on:input=move |ev| z_in.set(event_target_value(&ev)) /></label>
                <p class="verdict" data-testid="al-zout" role="status" aria-live="polite">
                    {move || match inv_text(&z_in.get()) { Ok(s) | Err(s) => s }}
                </p>
            </div>
            <WhyPanel>
                <RichText text="Moving every guest from room $n$ to room $2n$ never puts two guests in one room, and it frees exactly the odd rooms, so infinitely many newcomers fit. In the same spirit $\\alpha(n) = (-1)^n \\lceil n/2 \\rceil$ lists $0, -1, 1, -2, 2, \\dots$: it hits every integer once. The inverse $\\alpha^{-1}(z) = 2z$ for $z \\ge 0$ and $-2z - 1$ for $z < 0$ is our addition." />
            </WhyPanel>
        </LabFrame>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plan_texts() {
        assert_eq!(alpha_text("5").unwrap(), "α(5) = -3");
        assert_eq!(inv_text("-3").unwrap(), "α⁻¹(-3) = 5");
        assert_eq!(inv_text("−3").unwrap(), "α⁻¹(-3) = 5");
        assert!(alpha_text("-1").is_err());
        assert!(alpha_text("x").is_err());
        assert!(alpha_text("99999999999999999999").is_err());
        assert!(inv_text("").is_err());
    }

    #[test]
    fn busload_frees_odd_rooms() {
        let mut ms = Vec::new();
        push_move(&mut ms, true);
        assert_eq!(free_text(&ms), "Free rooms: 1, 3, 5, 7, …");
        for r in 1..=40 {
            assert_eq!(occupant(&ms, r) == Occ::Free, r % 2 == 1);
        }
        assert_eq!(occupant(&ms, 40), Occ::Old(20));
        ms.last_mut().unwrap().seated = true;
        assert_eq!(free_text(&ms), "Free rooms: none");
        assert!((1..=40).all(|r| occupant(&ms, r) != Occ::Free));
    }

    #[test]
    fn occupants_match_engine_forward_maps() {
        let mut ms = Vec::new();
        push_move(&mut ms, false);
        push_move(&mut ms, true);
        push_move(&mut ms, false);
        for g in 1..=50u64 {
            let room = shift_one(double(shift_one(g).unwrap()).unwrap()).unwrap();
            assert_eq!(occupant(&ms, room), Occ::Old(g));
        }
        // never panics, even for many moves
        for i in 0..(MAX_MOVES + 5) {
            push_move(&mut ms, i % 3 == 0);
        }
        assert!(ms.len() <= MAX_MOVES);
        for r in 1..=ROOMS {
            let _ = occupant(&ms, r);
        }
    }
}
