# whoever has to agree: in the player's own hand, and on the screen
import sys
R=sys.argv[1]+'/'
def ed(f,*prs):
    p=R+f; t=open(p).read()
    for a,b in prs:
        n=t.count(a)
        if n!=1: print(f'!! {f}: {n} x {a[:90]!r}'); continue
        t=t.replace(a,b)
    open(p,'w').write(t)
ed('rust/crates/bloom_godot/src/trigger.rs',
 ("""use bloom_core::life::wield::{Did, Pull, Wield};
""","""use bloom_core::life::wield::{Did, Pull, Wield};
use bloom_core::life::wrought::trigger::{Before, Why, Would};
"""),
 ("""    Blow { s: Swing, charge: f32, arm: Arm },
    In(u8),
}
""","""    Blow { s: Swing, charge: f32, arm: Arm },
    In(u8),
    /// whoever has been made into it has said no, or her hand has closed
    Wont(Before),
    Went(Before),
}
"""),
 ("""    flashes: u32,
    ammo: u32,
}
impl Default for Trigger {""","""    flashes: u32,
    ammo: u32,
    /// what whoever has been made into it makes of whoever stands before the barrel, and when she was asked last
    her: Option<Before>,
    asked: f32,
    /// after a shot the glass mists over, from the inside: 1 .. 0
    mist: f32,
}
impl Default for Trigger {"""),
 ("""worked: 0.0, flashes: 0, ammo: 0 }""","""worked: 0.0, flashes: 0, ammo: 0, her: None, asked: 0.0, mist: 0.0 }"""),
 ("""                self.wield.take(p, s.data as u16, 1.7);
""","""                self.wield.take(p, s.data as u16, 1.7);
                // (a hand that likes whoever draws it is there by itself)
                if st.soc.is_quick_with_it(&p, PLAYER) {
                    self.wield.of *= 0.5;
                }
"""),
 ("""        self.stack = s;
        self.wield.left = st.soc.p(PLAYER).body.arms()[1] < 0.2 && self.wield.piece.is_some_and(|p| !p.class.two());
    }
""","""        self.stack = s;
        self.wield.left = st.soc.p(PLAYER).body.arms()[1] < 0.2 && self.wield.piece.is_some_and(|p| !p.class.two());
        // ---- whoever has been made into it is asked beforehand, ten times a second, so that whoever pulls need not wait for the answer
        let mine = self.wield.piece.filter(|p| st.soc.has_to_agree(p));
        if mine.is_none() || self.her.is_some_and(|h| mine.is_some_and(|p| p.wrought != h.no)) {
            self.her = None;
        }
        if let Some(p) = mine.filter(|_| self.her.is_none() || st.time - self.asked >= 0.1 || st.time < self.asked) {
            let (eye, look) = (st.you.eye, st.you.look);
            self.her = st.before_the_barrel(&p, PLAYER, eye, look, self.sight > 0.5);
            self.asked = st.time;
            // (now and then she does not wait to be asked)
            if self.her.is_some_and(|h| h.herself) && self.wield.ready() {
                self.nudge = true;
            }
        }
        self.wield.wont = self.her.is_some_and(|h| h.would != Would::Yes);
    }
"""),
 ("""                Owed::In(n) => st.feed_in(PLAYER, &mut self.wield, n),
            }
""","""                Owed::In(n) => st.feed_in(PLAYER, &mut self.wield, n),
                Owed::Wont(b) => st.she_refuses(&b, PLAYER),
                Owed::Went(b) => st.it_has_gone_off(&b, PLAYER),
            }
"""),
 ("""        self.wield.sure = (0.45 + 0.35 * skill[0] + 0.2 * self.know - 0.05 * speed).clamp(0.05, 1.0);
""","""        self.wield.sure = (0.45 + 0.35 * skill[0] + 0.2 * self.know - 0.05 * speed).clamp(0.05, 1.0);
        if let Some(h) = self.her {
            // (she holds her breath with one)
            self.wield.sure = 1.0 - (1.0 - self.wield.sure) * h.sway;
        }
        self.mist = (self.mist - dt * 0.42).max(0.0);
"""),
 ("""                let spread = if true_ { -arm.spread } else { arm.spread * (0.5 - 0.9 * aimed) + speed.min(5.0) * 0.5 + 3.0 * (1.0 - skill) * (1.0 - 0.6 * aimed) + self.wield.heat * 2.2 };
""","""                // (whose hand that is says how far it shakes with one's own)
                let (shaky, sway) = self.her.map_or((1.0, 1.0), |h| (h.shaky, h.sway));
                let arm = &Arm { spread: arm.spread * shaky, ..*arm };
                let spread = if true_ { -arm.spread } else { arm.spread * (0.5 - 0.9 * aimed) + (speed.min(5.0) * 0.5 + 3.0 * (1.0 - skill) * (1.0 - 0.6 * aimed)) * sway + self.wield.heat * 2.2 };
"""),
 ("""                self.owed.push(Owed::Shot { from, look, spread, hot, charge: c, arm });
""","""                self.owed.push(Owed::Shot { from, look, spread, hot, charge: c, arm });
                if let Some(h) = self.her {
                    self.owed.push(Owed::Went(h));
                    self.mist = 1.0;
                }
"""),
 ("""            Pull::Not => return false,
        }
        true
    }
""","""            Pull::Not => return false,
            Pull::Wont => {
                // nothing closes. One feels it in the wrist
                self.climb[0] -= 0.006;
                self.owed.extend(self.her.map(Owed::Wont));
            }
        }
        true
    }
"""),
 ("""        if let Some(p) = t.wield.piece {
            d.set("weapon", &crate::arms::brief(&p));
        }
""","""        if let Some(p) = t.wield.piece {
            d.set("weapon", &crate::arms::brief(&p));
        }
        // what whoever has been made into it would say: 0 yes; 1 there is nobody awake in it, 2 a child, 3 somebody she likes, 4 somebody who was born, 5 not before she has said who that is
        if let Some(h) = t.her {
            let no = match h.would { Would::Yes => 0, Would::No(Why::Dark) => 1, Would::No(Why::Child) => 2, Would::No(Why::Fond) => 3, Would::No(Why::Born) => 4, Would::No(Why::Named) => 5 };
            d.set("wont", no);
            d.set("mist", t.mist);
        }
"""),
)
ed('godot/scripts/player.gd',
 ("""	game.hud.arms.eye(_trig if _raise > 0.86 else {})
""","""	game.hud.arms.eye(_trig if _raise > 0.86 else {})
	game.hud.arms.wont = _trig.get("wont", 0)
"""),
)
ed('godot/scripts/ui/arms_hud.gd',
 ("""var _wound := 0.0
""","""var _wound := 0.0
var wont: int = 0  # what whoever has been made into it says to whoever stands before the barrel (`trigger`): 0 is yes, 2 a child
var _mist := 0.0  # how far the glass has misted over, from the inside
var _lid := 0.0  # how far the lid is down before it
"""),
 ("""	_near = t.get("glass", 1.0) if t.has("weapon") else 1.0
""","""	_near = t.get("glass", 1.0) if t.has("weapon") else 1.0
	_mist = t.get("mist", 0.0)
"""),
 ("""	_close = move_toward(_close, 1.0 if close else 0.0, dt * 8.0)
""","""	_close = move_toward(_close, 1.0 if close else 0.0, dt * 8.0)
	# (it is an eye: it blinks, and before a child it is shut)
	var blinks := _by == Eyeglass.WORKS and fposmod(_t, 5.3) < 0.09
	_lid = move_toward(_lid, 1.0 if _by == Eyeglass.WORKS and wont == 2 or blinks else 0.0, dt * 14.0)
"""),
 ("""		glass.keep([_by, _near, roundi(_wound * 24.0), roundi(_t * 20.0) if _by == Eyeglass.VISITOR else 0])
""","""		glass.keep([_by, _near, roundi(_wound * 24.0), roundi(_t * 20.0) if _by == Eyeglass.VISITOR else 0, roundi(_lid * 16.0), roundi(_mist * 24.0)])
"""),
 ("""	return [hud.hold.get("cross", "") if hud.hold.get("arm", false) else "", roundi(_astray * UI.k), roundi(_close * 8.0)]
""","""	return [hud.hold.get("cross", "") if hud.hold.get("arm", false) else "", roundi(_astray * UI.k), roundi(_close * 8.0), wont > 0]
"""),
 ("""	Eyeglass.paint(c, hud.size, _near, _by, _t, Vector2.ZERO, _wound)
""","""	Eyeglass.paint(c, hud.size, _near, _by, _t, Vector2.ZERO, _wound, _lid, _mist)
"""),
 ("""	var kind: String = h.get("cross", "hand") if h.get("arm", false) else "hand"
""","""	var kind: String = h.get("cross", "hand") if h.get("arm", false) else "hand"
	# (whoever has to agree and does not: a lid that is shut)
	if wont > 0 and h.get("arm", false):
		kind = "lid"
"""),
 ("""	dot.call(1.0)
	match kind:
""","""	if kind != "lid":
		dot.call(1.0)
	match kind:
		"lid":
			bends.append([12.0, 0.30, PI - 0.30])
			for d: float in [-0.62, 0.0, 0.62]:
				var n := Vector2.DOWN.rotated(d)
				strokes.append(Rect2(at + n * 16.5 - Vector2(1.0, 1.0), Vector2(2.0, 2.0)))
"""),
)
ed('godot/scripts/ui/eyeglass.gd',
 ("VISITOR, HUSBANDRY, ELDER, NOBODY }","VISITOR, HUSBANDRY, ELDER, NOBODY, WORKS }"),
 ("""ELDER: ["17131f", "0a0614", "f0c050"],
}
""","""ELDER: ["17131f", "0a0614", "f0c050"],
	WORKS: ["6a5226", "0a1216", "0c0b0a"],
}
"""),
 ("""static func paint(on: CanvasItem, size: Vector2, near: float, maker: int, t: float, sway := Vector2.ZERO, charge := 0.0) -> void:
""","""## Of whoever has been made into one: `lid`, how far it is down, and `mist`, how far she has breathed on it.
static func paint(on: CanvasItem, size: Vector2, near: float, maker: int, t: float, sway := Vector2.ZERO, charge := 0.0, lid := 0.0, mist := 0.0) -> void:
"""),
 ("""	_mark(on, c, r, near, maker, ink, t, charge)
""","""	_mark(on, c, r, near, maker, ink, t, charge)
	if mist > 0.0 and maker == WORKS:
		on.draw_circle(c, r, Color(0.62, 0.66, 0.68, 0.30 * mist * mist))
		on.draw_texture_rect(_rim(), Rect2(c - Vector2(r, r), Vector2(r, r) * 2.0), false, Color(0.62, 0.66, 0.68, minf(1.4 * mist, 1.0)))
	if lid > 0.0:
		_shut(on, c, r, lid, ring)
"""),
 ("""static func _mark(on: CanvasItem,""","""## A lid of brass before it, that comes down from above.
static func _shut(on: CanvasItem, c: Vector2, r: float, lid: float, ring: Color) -> void:
	var low := -1.0 + 2.04 * minf(lid, 1.0)
	var pts := PackedVector2Array()
	for i in 33:
		var x := -1.0 + i / 16.0
		pts.append(c + Vector2(x, -sqrt(maxf(1.0 - x * x, 0.0))) * r)
	for i in 33:
		var x := 1.0 - i / 16.0
		var y := minf(low + 0.16 * (1.0 - x * x), sqrt(maxf(1.0 - x * x, 0.0)))
		pts.append(c + Vector2(x, maxf(y, -sqrt(maxf(1.0 - x * x, 0.0)))) * r)
	on.draw_colored_polygon(pts, Color("080706"))
	on.draw_polyline(pts.slice(33), ring.darkened(0.25), r * 0.014, true)


static func _mark(on: CanvasItem,"""),
 ("""		HUSBANDRY, ELDER, SETHAR:
""","""		WORKS:
			# (it is what somebody sees with. There is nothing drawn on it: one looks at whatever she looks at, and round the rim is the colour of her eye)
			for i in 72:
				var d := Vector2.from_angle(i * TAU / 72.0 + 0.03 * sin(i * 7.0))
				bar.call(d * (0.93 + 0.03 * sin(i * 3.7)), d * 0.995, w * 0.9, Color("3a5560", 0.30))
			on.draw_circle(c, r * 0.006, Color(ink, 0.75), true, -1, true)
		HUSBANDRY, ELDER, SETHAR:
"""),
)
