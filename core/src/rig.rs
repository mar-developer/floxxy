//! The rig: turns a pose into the rounded volumes of one chicken.
//!
//! Everything here works in the chicken's own frame (forward, left, up) and is
//! moved out into the world at the very end.

use crate::chickens::{Beak, Chicken, Lump, Spike, TailFeather};
use crate::draw::{Drawing, Finish, Scratch, draw};
use crate::maths::{PI, Turn, Vec3, clamp, cos, degrees, ease, max, mix, sin, sqrt, vec3};
use crate::pose::{BodyPose, FootPose, HeadPose, Pose, Side, TailPose, WingPose};
use crate::view::{TILT_COS, View};
use crate::volume::{Paint, Part, Solid, Volume};

const UP: Vec3 = vec3(0.0, 0.0, 1.0);
const DOWN: Vec3 = vec3(0.0, 0.0, -1.0);
const BACK: Vec3 = vec3(-1.0, 0.0, 0.0);

/// Short lengths that make up a neck.
const NECK_STEPS: usize = 8;
/// How far the straight lengths that make up a curved feather may stray from
/// the curve. A fifth of a pixel at the largest size on the sharpest screen.
const CURL_STRAY: f32 = 0.0006;

/// The skeleton and volumes of one chicken, ready to be posed and drawn.
///
/// A rig never changes once made, and it holds no pose, so any number of
/// chickens can be drawn from one or from several.
#[derive(Clone, Debug)]
pub struct Rig {
    chicken: Chicken,
}

/// The joints of one posed leg, in the chicken's own frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LegJoints {
    /// Where the leg leaves the body.
    pub hip: Vec3,
    /// The backward-pointing joint half way down.
    pub hock: Vec3,
    /// The middle of the foot. The same as the foot's target if it is in reach.
    pub foot: Vec3,
}

/// The body's position, with its own directions.
struct Trunk {
    pivot: Vec3,
    at: Vec3,
    turn: Turn,
}

impl Trunk {
    fn place(&self, p: Vec3) -> Vec3 {
        self.turn.apply(p - self.pivot) + self.at
    }

    fn put(&self, volume: Volume) -> Volume {
        volume.moved(
            |p| self.turn.apply(p),
            self.at - self.turn.apply(self.pivot),
        )
    }
}

impl Rig {
    /// Builds the rig for a chicken from [`crate::chickens`].
    pub fn new(chicken: &Chicken) -> Self {
        Self {
            chicken: chicken.clone(),
        }
    }

    /// The chicken this rig is for.
    pub fn chicken(&self) -> &Chicken {
        &self.chicken
    }

    /// How tall the chicken stands at rest, from its feet to the top of its
    /// comb, in rig units.
    pub fn height(&self) -> f32 {
        self.chicken.shape.height
    }

    /// The view that makes this chicken stand about `points` tall on screen.
    pub fn view_for_height(&self, points: f32, density: f32) -> View {
        View {
            points_per_unit: points / (self.height() * TILT_COS),
            density,
        }
    }

    /// Standing still, facing right.
    pub fn rest_pose(&self) -> Pose {
        let shape = &self.chicken.shape;
        let foot = |side: f32| FootPose {
            place: vec3(shape.leg.stance[0], shape.leg.stance[1] * side, 0.0),
            yaw: 0.12 * side,
            pitch: 0.0,
            curl: 0.0,
        };
        Pose {
            place: [0.0, 0.0],
            heading: 0.0,
            lift: 0.0,
            body: BodyPose::default(),
            head: HeadPose {
                place: shape.head.rest,
                yaw: 0.0,
                pitch: 0.0,
                roll: 0.0,
                beak_open: 0.0,
            },
            wings: [WingPose::default(); 2],
            feet: [foot(1.0), foot(-1.0)],
            tail: TailPose {
                lift: 0.0,
                spread: 1.0,
                swing: 0.0,
            },
            eyes_open: 1.0,
        }
    }

    /// Where the middle of the head must be for the tip of the beak to touch
    /// `target`, with the head turned and the beak open the way `head` has it.
    /// Use it to aim a peck, or to hold on to something with the beak. The tip
    /// is that of the top half, which is the one that hooks over things.
    pub fn head_place_for_beak(&self, head: &HeadPose, target: Vec3) -> Vec3 {
        let tip = beak_tip(&self.chicken.shape.head.beak, head.beak_open);
        target - Turn::new(head.yaw, head.pitch, head.roll).apply(tip)
    }

    /// Where the head really ends up, given how far the neck reaches.
    pub fn head_place(&self, pose: &Pose) -> Vec3 {
        let trunk = self.trunk(pose);
        let base = trunk.place(self.chicken.shape.neck.base);
        let gap = pose.head.place - base;
        let far = gap.length();
        let reach = self.chicken.shape.neck.reach;
        if far > reach {
            base + gap * (reach / far)
        } else {
            pose.head.place
        }
    }

    /// The length of a leg's upper and lower bones.
    pub fn leg_lengths(&self) -> (f32, f32) {
        let leg = &self.chicken.shape.leg;
        (leg.thigh, leg.shank)
    }

    /// Works out one leg from the hip and the foot's target. Both bones keep
    /// their lengths whatever the pose asks for.
    pub fn leg(&self, pose: &Pose, side: Side) -> LegJoints {
        let leg = &self.chicken.shape.leg;
        let trunk = self.trunk(pose);
        let hip = trunk.place(match side {
            Side::Left => leg.hip,
            Side::Right => leg.hip.flip(),
        });
        let target = pose.feet[side as usize].place;
        bend_leg(hip, target, [leg.thigh, leg.shank], &trunk.turn)
    }

    /// Draws the chicken in a pose.
    ///
    /// The drawing is empty (see [`Drawing::is_empty`]) if there is nothing
    /// sensible to draw: a number in the pose or the view is not a real one, the
    /// view has no size, or the picture would be larger than 4 million pixels or
    /// more than a million pixels from the world's origin.
    pub fn draw(&self, pose: &Pose, view: &View, finish: Finish) -> Drawing {
        let mut drawing = Drawing::default();
        self.draw_into(pose, view, finish, &mut Scratch::default(), &mut drawing);
        drawing
    }

    /// The same as [`Rig::draw`], but into a drawing that is already there. Its
    /// memory and that of `scratch` are used again, which saves asking for
    /// several megabytes for every picture. Keep one of each for a chicken.
    pub fn draw_into(
        &self,
        pose: &Pose,
        view: &View,
        finish: Finish,
        scratch: &mut Scratch,
        drawing: &mut Drawing,
    ) {
        if self
            .try_draw(pose, view, finish, scratch, drawing)
            .is_none()
        {
            drawing.clear();
        }
    }

    fn try_draw(
        &self,
        pose: &Pose,
        view: &View,
        finish: Finish,
        scratch: &mut Scratch,
        drawing: &mut Drawing,
    ) -> Option<()> {
        if !pose.is_finite() {
            return None;
        }
        let mut parts = self.parts(pose);
        let mut shade = self.shade(pose);
        let (s, c) = (sin(pose.heading), cos(pose.heading));
        let turn = |p: Vec3| vec3(p.x * c + p.y * s, p.x * s - p.y * c, p.z);
        let shift = vec3(pose.place[0], pose.place[1], pose.lift);
        let solid = parts.iter_mut().flat_map(|part| &mut part.volumes);
        for volume in solid.chain(&mut shade) {
            *volume = volume.moved(turn, shift);
        }
        draw(
            &parts,
            &shade,
            &self.chicken.colours,
            pose.lift,
            view,
            finish,
            scratch,
            drawing,
        )
    }

    /// The volumes that throw the shadow: the body, and the wings once they
    /// open. Head and tail are left out, because their shadows fall as loose
    /// blobs that read as dirt.
    fn shade(&self, pose: &Pose) -> Vec<Volume> {
        let trunk = self.trunk(pose);
        let mut shade: Vec<Volume> = self
            .chicken
            .shape
            .torso
            .volumes
            .first()
            .map(|lump| trunk.put(lump_volume(lump, 0.95)))
            .into_iter()
            .collect();
        let wing = &self.chicken.shape.wing;
        for (side, held) in [1.0, -1.0].into_iter().zip(&pose.wings) {
            let open = ease(held.open);
            if open > 0.0 {
                let from = vec3(wing.shoulder.x - 0.3 * wing.length[0], 0.0, wing.shoulder.z);
                let reach = (wing.arm + 0.4 * wing.length[1]) * cos(held.flap) * open;
                let to = from + vec3(0.0, side * (wing.shoulder.y + reach), 0.0);
                let r = 0.55 * wing.length[0] + 0.03;
                shade.push(trunk.put(Volume::round(from, to, r, r * 0.8)));
            }
        }
        shade
    }

    fn trunk(&self, pose: &Pose) -> Trunk {
        let pivot = self.chicken.shape.torso.pivot;
        Trunk {
            pivot,
            at: pivot + pose.body.shift,
            turn: Turn::new(pose.body.yaw, pose.body.pitch, pose.body.roll),
        }
    }

    /// The cape hangs over the front of the wings, so it and everything on the
    /// head count as this much nearer to the viewer than they are.
    fn drape(&self) -> f32 {
        if self.has_cape() { DRAPE } else { 0.002 }
    }

    fn has_cape(&self) -> bool {
        self.chicken.shape.cape.feathers > 0 && self.chicken.sizes.cape > 0.0
    }

    /// Every part of the chicken in its own frame.
    pub(crate) fn parts(&self, pose: &Pose) -> Vec<Part> {
        let shape = &self.chicken.shape;
        let sizes = &self.chicken.sizes;
        let trunk = self.trunk(pose);
        let puff = 1.0 + 0.07 * clamp(pose.body.puff, 0.0, 1.0) + 0.16 * sizes.fluff;

        // Laid out on the body as it is at rest, then moved with it.
        let lumps: Vec<Volume> = shape
            .torso
            .volumes
            .iter()
            .map(|lump| lump_volume(lump, puff))
            .collect();
        let solid = Solid {
            volumes: &lumps,
            blend: shape.torso.blend,
        };

        let mut body = Part::new(Paint::Body, shape.torso.blend);
        for lump in &lumps {
            body.run([trunk.put(*lump)]);
        }

        let mut parts = Vec::with_capacity(20);
        self.legs(pose, &mut body, &mut parts);
        if sizes.fluff > 0.0 {
            // Tufts round the breast, the belly and the back end, below the wings.
            let r = lumps[0].from_radius;
            let mut tufts = Part::new(Paint::Body, 0.08 * r);
            for (x, y, z, share) in FLUFF {
                let from = lumps[0].from.mix(lumps[0].to, 0.5 - 0.5 * x);
                let r = r * share * sizes.fluff;
                let (at, _) = solid.lay_on(from + vec3(x, y, z) * (3.0 * r), -0.55 * r, 1.0);
                tufts.run([trunk.put(Volume::ball(at, r))]);
            }
            parts.push(tufts);
        }
        self.tail(pose, &trunk, &mut parts);
        self.wings(pose, &trunk, &solid, &mut parts);
        self.head_and_neck(pose, &trunk, &solid, puff, &mut body, &mut parts);
        parts.push(body);
        parts
    }

    fn legs(&self, pose: &Pose, body: &mut Part, parts: &mut Vec<Part>) {
        let leg = &self.chicken.shape.leg;
        let feathers = self.chicken.sizes.leg_feathers;
        let mut bare = Part::new(Paint::Leg, 0.0);
        let mut tufts = Part::new(Paint::Body, 0.03);

        for side in [Side::Left, Side::Right] {
            let joints = self.leg(pose, side);
            let foot = &pose.feet[side as usize];
            let [top, bottom] = leg.thigh_radius;
            // Feathers cover the leg part of the way down to the hock.
            let hem = joints.hip.mix(joints.hock, leg.covered);
            body.run([Volume::round(joints.hip, hem, top, bottom)]);

            let r = leg.shank_radius;
            let ankle = joints.foot + UP * leg.toe_radius;
            bare.run([
                Volume::round(hem, joints.hock, r, r),
                Volume::round(joints.hock, ankle, r, r),
            ]);

            let turn = Turn::new(foot.yaw, foot.pitch, 0.0);
            let curl = clamp(foot.curl, 0.0, 1.0);
            for (angle, share) in [(0.0, 1.0), (0.68, 0.86), (-0.68, 0.86), (PI, 0.55)] {
                let backward = angle == PI;
                let angle = if backward {
                    PI
                } else {
                    angle * (1.0 - 0.75 * curl)
                };
                let drop = if backward { -0.2 } else { -1.1 } * curl;
                let reach = leg.toe * share * (1.0 - 0.25 * curl);
                let toe = vec3(cos(angle) * cos(drop), sin(angle) * cos(drop), sin(drop));
                let tip = ankle + turn.apply(toe) * reach;
                bare.run([Volume::round(
                    ankle,
                    tip,
                    leg.toe_radius,
                    leg.toe_radius * 0.72,
                )]);
            }

            if feathers > 0.0 {
                // Fluff down the leg, spreading over the foot like a slipper. The
                // tips of the toes stick out in front.
                let r = r + 0.3 * leg.toe * feathers;
                let low = joints.hock.mix(ankle, 0.7);
                tufts.run([
                    Volume::round(hem, joints.hock, r * 1.25, r * 1.1),
                    Volume::round(joints.hock, low, r * 1.1, r),
                ]);
                for (angle, share) in [(0.0, 0.45), (1.2, 0.6), (-1.2, 0.6), (PI, 0.5)] {
                    let over = vec3(cos(angle), sin(angle), 0.0) * (leg.toe * share);
                    let tip = ankle + turn.apply(over) + UP * (0.35 * r);
                    tufts.run([Volume::round(low, tip, r * 0.8, r * 0.7)]);
                }
            }
        }
        parts.push(bare);
        if feathers > 0.0 {
            parts.push(tufts.nearer(0.02));
        }
    }

    fn tail(&self, pose: &Pose, trunk: &Trunk, parts: &mut Vec<Part>) {
        let tail = &self.chicken.shape.tail;
        self.cushion(pose, trunk, parts);
        let size = self.chicken.sizes.tail;
        if size <= 0.0 {
            return;
        }
        let mut part = Part::new(Paint::Tail, 0.0);
        let spread = max(pose.tail.spread, 0.0);
        for feather in &tail.feathers {
            let sides: &[f32] = if feather.side == 0.0 {
                &[1.0]
            } else {
                &[1.0, -1.0]
            };
            for side in sides {
                let swing = pose.tail.swing + feather.side * side * degrees(tail.fan) * spread;
                let volumes = tail_feather(
                    tail.root,
                    feather,
                    size,
                    swing,
                    degrees(feather.rise) + pose.tail.lift,
                    tail.thin,
                );
                part.run(volumes.map(|volume| trunk.put(volume)));
            }
        }
        parts.push(part);
    }

    /// The round cushion of a breed with no hard tail feathers. It tips and
    /// swings with the tail it stands in for.
    fn cushion(&self, pose: &Pose, trunk: &Trunk, parts: &mut Vec<Part>) {
        let size = self.chicken.sizes.cushion;
        if size <= 0.0 {
            return;
        }
        let root = self.chicken.shape.tail.root;
        let r = self.chicken.shape.torso.volumes[0].radius[0] * 0.5 * size;
        let turn = Turn::new(-pose.tail.swing, -0.5 * pose.tail.lift, 0.0);
        let mut part = Part::new(Paint::Tail, 0.12 * r).nearer(0.03);
        for ball in pom_pom(root + turn.apply(vec3(-0.25, 0.0, -0.1) * r), r) {
            part.run([trunk.put(ball)]);
        }
        parts.push(part);
    }

    fn wings(&self, pose: &Pose, trunk: &Trunk, solid: &Solid, parts: &mut Vec<Part>) {
        let wing = &self.chicken.shape.wing;
        let size = self.chicken.sizes.wings;
        if size <= 0.0 {
            return;
        }
        for (side, held) in [1.0, -1.0].into_iter().zip(&pose.wings) {
            let open = ease(held.open);
            let shut = 1.0 - open;

            // Folded, the arm hangs down the side of the body. As the wing
            // opens it swings out to the side, and then follows the flap.
            let hang = mix(-degrees(wing.hang), held.flap, open);
            let sweep = held.sweep * open;
            let level = vec3(sin(sweep), side * cos(sweep), 0.0);
            let span = level * cos(hang) + UP * sin(hang);
            let aft = vec3(-cos(sweep), side * sin(sweep), 0.0);
            let aft = (aft - UP * (degrees(wing.slope) * shut)).unit_or(BACK);
            let span = (span - aft * span.dot(aft)).unit_or(UP);
            let face = span.cross(aft).unit_or(UP);

            let shoulder = vec3(wing.shoulder.x, wing.shoulder.y * side, wing.shoulder.z);
            let arm = wing.arm * size * mix(wing.folded_arm, 1.0, open);
            let wrist = shoulder + span * (arm * 0.5) - aft * (0.16 * arm * open);
            let hand = shoulder + span * arm - aft * (0.06 * arm * open);

            // Folded feathers lie on the body, however plump it is.
            let lay = |p: Vec3, clearance: f32| {
                let (p, out) = solid.lay_on(p, clearance, shut);
                (p, face.mix(out * face_sign(face, out), shut).unit_or(face))
            };
            // The flight feathers are tucked under the rest.
            let thick = wing.width[1] * size * WING_THIN;
            let (under, over) = (thick * 0.3, thick * 1.1);

            let mut covert = Part::new(Paint::Wing, 0.03).nearer(0.028);
            let mut flight = Part::new(Paint::Flight, 0.0).nearer(0.004);
            let [near, far] = wing.arm_radius;
            let (a, flat) = lay(shoulder, over);
            let (b, _) = lay(wrist, over);
            let (c, _) = lay(hand, over);
            covert.run(
                [
                    Volume::round(a, b, near * size, mix(near, far, 0.5) * size),
                    Volume::round(b, c, mix(near, far, 0.5) * size, far * size),
                ]
                .map(|volume| trunk.put(volume.pressed(flat, WING_THIN * 1.5))),
            );

            // Fluffy feathers are short and broad with round tips, so that an open
            // wing ends in soft scallops. Folded, it is like any other.
            let soft = open * clamp(self.chicken.sizes.fluff, 0.0, 1.0);
            let last = max(wing.feathers as f32 - 1.0, 1.0);
            for index in 0..wing.feathers {
                let tucked = index >= wing.flight_from;
                let u = index as f32 / last;
                let u = if tucked { mix(u, 0.42, shut) } else { u };
                let root = if u < 0.5 {
                    a.mix(b, u * 2.0)
                } else {
                    b.mix(c, u * 2.0 - 1.0)
                };
                // Open, the feathers fan from straight back at the body to
                // nearly straight out at the hand. Folded, they gather to a
                // point toward the tail.
                let fan = open * (0.1 + 1.15 * u * u) - shut * degrees(wing.gather) * (u - 0.3);
                let along = aft * cos(fan) + span * sin(fan);
                let length = mix(wing.length[0], wing.length[1], index as f32 / last) * size;
                let length = length * mix(1.0, 0.8, soft);
                let (part, clearance) = if tucked {
                    (&mut flight, under)
                } else {
                    (&mut covert, over)
                };
                let (root, _) = lay(root, clearance);
                let (middle, middle_flat) = lay(root + along * (length * 0.5), clearance);
                let (tip, tip_flat) = lay(root + along * length, clearance);
                let [r0, r1, r2] = wing.width.map(|width| width * size);
                let (r1, r2) = (r1 * mix(1.0, 1.2, soft), mix(r2, r1 * 1.2, soft));
                part.run(
                    [
                        Volume::round(root, middle, r0, r1).pressed(middle_flat, WING_THIN),
                        Volume::round(middle, tip, r1, r2).pressed(tip_flat, WING_THIN),
                    ]
                    .map(|volume| trunk.put(volume)),
                );
            }
            parts.push(flight);
            parts.push(covert);
        }
    }

    fn head_and_neck(
        &self,
        pose: &Pose,
        trunk: &Trunk,
        solid: &Solid,
        puff: f32,
        body: &mut Part,
        parts: &mut Vec<Part>,
    ) {
        let shape = &self.chicken.shape;
        let sizes = &self.chicken.sizes;
        let head = &shape.head;
        let at = self.head_place(pose);
        let turn = Turn::new(pose.head.yaw, pose.head.pitch, pose.head.roll);
        let on_head = |p: Vec3| turn.apply(p) + at;
        let put = |volume: Volume| volume.moved(|p| turn.apply(p), at);

        // The neck leaves the body one way and meets the head another, and
        // bends evenly between.
        let base = trunk.place(shape.neck.base);
        let top = on_head(head.join);
        let handle = (top - base).length() * shape.neck.bow;
        let leave = trunk.turn.apply(shape.neck.direction.unit_or(UP));
        let meet = turn.apply((-head.join).unit_or(UP));
        let bend = |t: f32| {
            let s = 1.0 - t;
            base * (s * s * s)
                + (base + leave * handle) * (3.0 * s * s * t)
                + (top - meet * handle) * (3.0 * s * t * t)
                + top * (t * t * t)
        };
        let [low, high] = shape.neck.radius.map(|radius| radius * puff);
        let neck = |from: f32| {
            (0..NECK_STEPS).map(move |step| {
                let a = mix(from, 1.0, step as f32 / NECK_STEPS as f32);
                let b = mix(from, 1.0, (step + 1) as f32 / NECK_STEPS as f32);
                let radius = |t: f32| mix(low, high, ease(t));
                Volume::round(bend(a), bend(b), radius(a), radius(b))
            })
        };
        let skull = || {
            head.volumes
                .iter()
                .map(|lump| put(lump_volume(lump, 1.0 + 0.5 * (puff - 1.0))))
        };

        let cape = &shape.cape;
        if !self.has_cape() {
            body.run(neck(0.0));
            for lump in skull() {
                body.run([lump]);
            }
        } else {
            let mut part = Part::new(Paint::Cape, 0.08).nearer(self.drape());
            part.run(neck(0.0));
            for lump in skull() {
                part.run([lump]);
            }
            // Feathers drape from the neck over the shoulders. Their tips stay
            // on the body while the neck moves.
            let leave = shape.neck.direction.unit_or(UP);
            let left = vec3(0.0, 1.0, 0.0);
            let front = left.cross(leave).unit_or(UP);
            let root_at = bend(cape.start + 0.12);
            let root_radius = mix(low, high, ease(cape.start + 0.12));
            let mut feathers = Vec::with_capacity(cape.feathers * 2);
            for index in 0..cape.feathers {
                let round = 2.0 * PI * (index as f32 + 0.5) / cape.feathers as f32;
                let out = front * cos(round) + left * sin(round);
                // Longer down the back than down the breast.
                let behind = 0.5 - 0.5 * cos(round);
                let drop = mix(cape.drop, cape.back, behind) * sizes.cape;
                // Broader there too, to close the ranks where they spread out.
                let broad = sizes.cape * mix(1.0, 1.3, behind);
                let [r0, r1, r2] = cape.width.map(|width| width * broad);
                let r0 = r0 * mix(1.0, 1.35, behind);
                let flare = mix(cape.flare[0], cape.flare[1], behind) * sizes.cape;
                // The sides lie over the front of the wings.
                let beside = sin(round) * sin(round);
                let clearance = r1 * CAPE_THIN * mix(mix(0.4, -0.2, behind), 1.2, beside);
                let lay = |share: f32| {
                    let p = shape.neck.base + out * (flare * mix(0.6, 1.0, share))
                        - leave * (drop * share);
                    solid.lay_on(p, clearance, 1.0)
                };
                let (middle, middle_flat) = lay(0.35);
                let (tip, tip_flat) = lay(1.0);
                let root = root_at + trunk.turn.apply(out) * (root_radius - r0 * 0.8);
                let flat = trunk.turn.apply(middle_flat);
                feathers.extend([
                    Volume::round(root, trunk.place(middle), r0, r1).pressed(flat, 0.6),
                    trunk.put(
                        Volume::round(middle, tip, r1, r2)
                            .pressed(middle_flat.mix(tip_flat, 0.5).unit_or(UP), CAPE_THIN),
                    ),
                ]);
            }
            part.run(feathers);
            parts.push(part);
        }

        self.comb_and_wattles(&turn, at, parts);
        self.face(pose, &put, parts);

        if sizes.crest > 0.0 {
            // A pom-pom on the head. Swept, it is smaller, sits further back and
            // clears the brow, and long soft locks stream out behind it.
            let r = head.volumes[0].radius[0];
            let size = r * sizes.crest;
            let mut crest = Part::new(Paint::Crest, 0.12 * size).nearer(self.drape() + 0.01);
            // A small one sits low, so that it grows out of the head.
            let middle = vec3(-0.35, 0.0, 0.4 + 0.5 * sizes.crest) * r;
            let sweep = sizes.crest_sweep;
            let middle = middle + vec3(-0.3, 0.0, -0.05) * (size * sweep);
            for ball in pom_pom(middle, size * (1.0 - 0.25 * sweep)) {
                crest.run([put(ball)]);
            }
            if sweep > 0.0 {
                for (side, rise, length) in LOCKS {
                    let way = |rise: f32| {
                        let flat = cos(degrees(rise));
                        let (side, up) = (degrees(side), sin(degrees(rise)));
                        vec3(-cos(side) * flat, sin(side) * flat, up)
                    };
                    let length = 0.5 * length * size * sweep;
                    let bend = middle + way(rise) * (length + 0.3 * size);
                    let tip = bend + way(rise - 20.0) * length;
                    crest.run([
                        put(Volume::round(middle, bend, 0.52 * size, 0.44 * size)),
                        put(Volume::round(bend, tip, 0.44 * size, 0.36 * size)),
                    ]);
                }
            }
            parts.push(crest);
        }
        if sizes.muff > 0.0 {
            let r = head.volumes[0].radius[0];
            let mut muff = Part::new(Paint::Cape, 0.12 * r).nearer(self.drape() + 0.015);
            for (x, y, z, share) in MUFF {
                let ball = Volume::ball(vec3(x, y, z) * r, r * share * sizes.muff);
                muff.run([put(ball)]);
            }
            parts.push(muff);
        }
        if sizes.bib > 0.0 {
            // Round patches that stand a hair further out than what they lie on,
            // however puffed up it is.
            let mut bib = Part::new(Paint::Cape, 0.02).nearer(0.001);
            let patches = |volume: Volume, all: &[(f32, f32, f32, f32)], size: f32| {
                let patch = |&(x, y, z, wide): &(f32, f32, f32, f32)| {
                    cap(volume, vec3(x, y, z).unit_or(UP), wide * size)
                };
                all.iter().map(patch).collect::<Vec<_>>()
            };
            // 1 while it looks ahead, and 0 with the head turned to the back. The
            // face draws in then, not to show as a sliver past the head.
            let ahead = |turn: &Turn| turn.apply(vec3(1.0, 0.0, 0.0));
            let ahead = clamp(1.5 * ahead(&turn).dot(ahead(&trunk.turn)), 0.0, 1.0);
            let breast = lump_volume(&shape.torso.volumes[0], puff);
            let breast = patches(breast, &BREAST, sizes.bib);
            bib.run(breast.into_iter().map(|patch| trunk.put(patch)));
            let skull = lump_volume(&head.volumes[0], 1.0 + 0.5 * (puff - 1.0));
            let face = patches(skull, &CHEEKS, sizes.bib * mix(0.9, 1.0, ahead));
            bib.run(face.into_iter().map(&put));

            // The throat joins the two. It is laid on the body, as the chin and
            // the breast run softly into each other there, and sinks into it when
            // the head turns back.
            let solid = Solid {
                volumes: &body.volumes,
                blend: body.blend,
            };
            let r = 0.65 * low * sizes.bib;
            let clearance = mix(-1.4 * r, 0.012 - r, ahead);
            for side in [-1.0, 0.0, 1.0] {
                let chin = head.volumes[0].from + vec3(0.1, 0.06 * side, -0.08);
                let chin = put(Volume::ball(chin, r)).from;
                let breast = shape.torso.volumes[0].from + vec3(0.15, 0.06 * side, 0.05);
                let breast = trunk.place(breast);
                let along = |step: usize| {
                    let p = chin.mix(breast, step as f32 / THROAT_STEPS as f32);
                    solid.lay_on(p, clearance, 1.0).0
                };
                let step = |step| Volume::round(along(step), along(step + 1), r, r);
                bib.run((0..THROAT_STEPS).map(step));
            }
            parts.push(bib);
        }
    }

    fn comb_and_wattles(&self, turn: &Turn, at: Vec3, parts: &mut Vec<Part>) {
        let shape = &self.chicken.shape;
        let sizes = &self.chicken.sizes;
        let mut red = Part::new(Paint::Comb, 0.012).nearer(self.drape());

        if let (Some(first), Some(skull), true) = (
            shape.comb.first(),
            shape.head.volumes.first(),
            sizes.comb > 0.0,
        ) {
            // The comb grows out of the top of the head, so it is scaled from
            // the root of its first point.
            let root = vec3(skull.from.x, 0.0, first.from[1]);
            for spike in &shape.comb {
                let grow = |[x, z]: [f32; 2]| root + (vec3(x, 0.0, z) - root) * sizes.comb;
                let [r0, r1] = spike.radius.map(|radius| radius * sizes.comb);
                let (from, to) = (grow(spike.from), grow(spike.to));
                let volume = |from, to, r0, r1, flat| {
                    Volume::round(from, to, r0, r1)
                        .pressed(flat, COMB_THIN)
                        .moved(|p| turn.apply(p), at)
                };
                let left = vec3(0.0, 1.0, 0.0);
                if sizes.comb_flop == 0.0 {
                    red.run([volume(from, to, r0, r1, left)]);
                    continue;
                }
                // The lower part stands, leaning a little, and the rest falls
                // over to the left.
                let (mut from, step) = (from + UP * (0.02 * sizes.comb), to - from);
                let (r0, r1) = (r0 * 1.2, r1 * 1.3);
                let runs = [(0.2, 0.75), (0.75, 0.45), (1.0, 0.55)].map(|(lean, share)| {
                    let lean = degrees(sizes.comb_flop) * lean;
                    let over = vec3(0.0, sin(lean), cos(lean));
                    let to = from + (vec3(step.x, 0.0, 0.0) + over * step.z) * share;
                    let flat = vec3(0.0, cos(lean), -sin(lean));
                    let part = (from, to, flat);
                    from = to;
                    part
                });
                let middle = [r0, mix(r0, r1, 0.4), mix(r0, r1, 0.7), r1];
                red.run(runs.into_iter().enumerate().map(|(index, (a, b, flat))| {
                    volume(a, b, middle[index], middle[index + 1], flat)
                }));
            }
            if let ([first, .., last], true) = (&shape.comb[..], sizes.comb_flop > 0.0) {
                // What the points grow out of, so that they hold together.
                let r = first.radius[0] * sizes.comb;
                let along = |spike: &Spike| {
                    let [x, z] = spike.from;
                    vec3(x * sizes.comb, 0.0, z + 0.02 * sizes.comb)
                };
                let bar = Volume::round(along(first), along(last), r, r);
                red.run([bar.moved(|p| turn.apply(p), at)]);
            }
        }
        if let (Some(skull), true) = (shape.head.volumes.first(), sizes.walnut > 0.0) {
            // On the brow, just above the beak.
            let r = skull.radius[0];
            for (x, y, z, share) in WALNUT {
                let spot = skull.from + vec3(x, y, z) * r;
                let ball = Volume::ball(spot, r * share * sizes.walnut);
                red.run([ball.moved(|p| turn.apply(p), at)]);
            }
        }

        let wattles = &shape.wattles;
        if wattles.length > 0.0 && sizes.wattles > 0.0 {
            // They hang, so they point mostly down whatever the head does.
            let hang = (turn.apply(DOWN) + DOWN * 1.5).unit_or(DOWN);
            for side in [wattles.at, wattles.at.flip()] {
                let from = turn.apply(side) + at;
                let [r0, r1] = wattles.radius.map(|radius| radius * sizes.wattles);
                let to = from + hang * (wattles.length * sizes.wattles);
                red.run([Volume::round(from, to, r0, r1)]);
            }
        }
        parts.push(red);
    }

    fn face(&self, pose: &Pose, put: &impl Fn(Volume) -> Volume, parts: &mut Vec<Part>) {
        let head = &self.chicken.shape.head;
        let lumps: Vec<Volume> = head
            .volumes
            .iter()
            .map(|lump| lump_volume(lump, 1.0))
            .collect();
        let solid = Solid {
            volumes: &lumps,
            blend: 0.035,
        };

        // Beak: the top half lifts a little, the bottom half drops open.
        let mut beak = Part::new(Paint::Beak, 0.0).nearer(self.drape());
        let shape = &head.beak;
        let gape = gape(pose.head.beak_open);
        beak.run([put(Volume::round(
            shape.at,
            beak_tip(shape, pose.head.beak_open),
            shape.radius,
            shape.radius * 0.22,
        ))]);
        let low = shape.at - UP * (shape.radius * 0.45);
        let jaw = vec3(cos(gape), 0.0, -sin(gape)) * (shape.length * 0.72);
        beak.run([put(Volume::round(
            low,
            low + jaw,
            shape.radius * 0.6,
            shape.radius * 0.2,
        ))]);
        parts.push(beak);

        let mut skin = Part::new(Paint::Face, 0.0).nearer(self.drape() + 0.01);
        let mut lobes = Part::new(Paint::Earlobe, 0.0).nearer(self.drape() + 0.045);
        let mut eyes = Part::new(Paint::Eye, 0.0).nearer(self.drape() + 0.05);
        let mut glints = Part::new(Paint::Glint, 0.0).nearer(self.drape() + 0.065);
        if self.chicken.sizes.muff > 0.0 {
            // Skin all the way across, between the cheeks.
            let r = head.volumes[0].radius[0];
            skin.run([put(Volume::ball(vec3(0.42, 0.0, -0.12) * r, 0.84 * r))]);
        }
        let open = clamp(pose.eyes_open, 0.0, 1.0);
        for side in [1.0, -1.0] {
            let mirror = |p: Vec3| vec3(p.x, p.y * side, p.z);
            if let Some(face) = &head.face {
                let (from, out) = solid.lay_on(mirror(face.from), 0.0, 1.0);
                let (to, _) = solid.lay_on(mirror(face.to), 0.0, 1.0);
                let [r0, r1] = face.radius;
                skin.run([put(Volume::round(from, to, r0, r1).pressed(out, 0.25))]);
            }

            if self.chicken.sizes.earlobes > 0.0 {
                let r = head.volumes[0].radius[0];
                let from = mirror(vec3(-0.05, 0.9, -0.3) * r);
                let (from, out) = solid.lay_on(from, 0.0, 1.0);
                let (to, _) = solid.lay_on(from + vec3(-0.02, 0.0, -0.22) * r, 0.0, 1.0);
                let r = 0.24 * r * self.chicken.sizes.earlobes;
                lobes.run([put(Volume::round(from, to, r, r * 0.8).pressed(out, 0.35))]);
            }

            let r = head.eye.radius;
            let (at, out) = solid.lay_on(mirror(head.eye.at), -0.08 * r, 1.0);
            // An eye shuts into a short level line, a little lower down.
            let along = UP.cross(out).unit_or(vec3(1.0, 0.0, 0.0));
            let shut = 1.0 - open;
            let thick = r * mix(0.32, 1.0, open);
            let half = along * ((r - thick) * 1.25);
            let at = at - UP * (r * 0.3 * shut);
            eyes.run([put(
                Volume::round(at - half, at + half, thick, thick).pressed(out, 0.26)
            )]);
            if head.eye.glint > 0.0 && open > 0.6 {
                // On the upper front of the eye.
                let ahead = vec3(1.0, 0.0, 0.0);
                let ahead = (ahead - out * ahead.dot(out)).unit_or(along);
                let spot = at + (UP * 0.36 + ahead * 0.3) * r + out * (r * 0.16);
                let size = r * head.eye.glint * ease((open - 0.6) / 0.4);
                glints.run([put(Volume::ball(spot, size).pressed(out, 0.4))]);
            }
        }
        parts.push(skin);
        if self.chicken.sizes.earlobes > 0.0 {
            parts.push(lobes);
        }
        parts.push(eyes);
        parts.push(glints);
    }
}

/// The angle between the halves of a beak that is this far open, from 0 to 1.
fn gape(open: f32) -> f32 {
    0.65 * clamp(open, 0.0, 1.0)
}

/// The tip of the top half of the beak, measured from the middle of the head.
fn beak_tip(beak: &Beak, open: f32) -> Vec3 {
    let lift = 0.25 * beak.length * gape(open);
    beak.at + vec3(beak.length, 0.0, lift - beak.droop)
}

/// Bends a leg with these two bone lengths so that it runs from `hip` to
/// `target`, or as near to it as the bones allow.
fn bend_leg(hip: Vec3, target: Vec3, [thigh, shank]: [f32; 2], body: &Turn) -> LegJoints {
    let gap = target - hip;
    let direction = gap.unit_or(DOWN);
    let longest = thigh + shank;
    let shortest = (thigh - shank).abs();
    // A leg that can reach is left alone, so the foot lands exactly.
    let asked = gap.length();
    let (far, foot) = if asked > longest {
        (longest, hip + direction * longest)
    } else if asked < shortest {
        (shortest, hip + direction * shortest)
    } else {
        (asked, target)
    };

    // The hock bends backward, square to the line from hip to foot. A leg
    // stretched straight back or straight ahead has no such direction. Swinging
    // it there from below turns the bend up or down, so that is what it gets.
    let back = body.apply(BACK);
    let square = |to: Vec3| to - direction * to.dot(direction);
    let mut bend = square(back);
    if bend.length() < 1e-3 {
        let behind = back.dot(direction) >= 0.0;
        bend = square(if behind { body.up } else { -body.up });
    }
    // Squared up once more, because a short one is mostly rounding.
    let bend = square(bend.unit_or(UP)).unit_or(UP);

    // How far down the leg the hock is. Bones of the same length can fold right
    // up, and then the foot is at the hip and the hock straight out from it.
    let along = if far > 1e-6 {
        0.5 * (far + (thigh - shank) * longest / far)
    } else {
        0.0
    };
    let along = clamp(along, -thigh, thigh);
    let out = sqrt(max((thigh - along) * (thigh + along), 0.0));
    LegJoints {
        hip,
        hock: hip + direction * along + bend * out,
        foot,
    }
}

/// How thin feathers and combs are, as a share of their width.
const WING_THIN: f32 = 0.3;
const CAPE_THIN: f32 = 0.35;
const COMB_THIN: f32 = 0.6;
const DRAPE: f32 = 0.04;

/// Balls that make up fluff: forward, left and up from the middle, and how big,
/// all as a share of the size of what they grow on.
type Tufts<const N: usize> = [(f32, f32, f32, f32); N];

/// Here the first three only say which way out from the body.
const FLUFF: Tufts<12> = [
    (1.0, 0.25, 0.25, 0.33),
    (1.0, -0.25, 0.25, 0.33),
    (0.95, 0.55, -0.15, 0.32),
    (0.95, -0.55, -0.15, 0.32),
    (0.9, 0.0, -0.3, 0.33),
    (0.45, 0.65, -0.6, 0.32),
    (0.45, -0.65, -0.6, 0.32),
    (-0.2, 0.75, -0.65, 0.33),
    (-0.2, -0.75, -0.65, 0.33),
    (-0.85, 0.5, -0.5, 0.33),
    (-0.85, -0.5, -0.5, 0.33),
    (-0.9, 0.0, -0.45, 0.33),
];
const WALNUT: Tufts<3> = [
    (0.75, 0.0, 0.6, 0.3),
    (0.62, 0.2, 0.68, 0.24),
    (0.62, -0.2, 0.68, 0.24),
];
const MUFF: Tufts<5> = [
    (0.45, 0.0, -1.15, 0.5),
    (0.2, 0.62, -0.95, 0.55),
    (0.2, -0.62, -0.95, 0.55),
    (-0.35, 0.85, -0.6, 0.55),
    (-0.35, -0.85, -0.6, 0.55),
];

/// The patches of a bib on the breast and on the head: which way each one faces
/// from the middle, and how far it reaches around from there, in degrees.
const BREAST: [(f32, f32, f32, f32); 4] = [
    (0.8, 0.45, -0.5, 44.0),
    (0.8, -0.45, -0.5, 44.0),
    (1.0, 0.0, -0.3, 40.0),
    (0.6, 0.0, -0.9, 36.0),
];
const CHEEKS: [(f32, f32, f32, f32); 3] = [
    (0.75, 0.55, -0.38, 33.0),
    (0.75, -0.55, -0.38, 33.0),
    (1.0, 0.0, -0.2, 40.0),
];
/// How many volumes make up each of the three strands of the throat.
const THROAT_STEPS: usize = 8;

/// What of a volume lies within an angle, in degrees, of a direction: a volume
/// that stands a hair out of it there, and is inside it everywhere else.
fn cap(of: Volume, way: Vec3, wide: f32) -> Volume {
    let out = 1.02;
    let shift = 0.5 * (out * out - 1.0) / (out - cos(degrees(wide)));
    Volume {
        from: of.from + way * (shift * of.from_radius),
        to: of.to + way * (shift * of.to_radius),
        from_radius: of.from_radius * (out - shift),
        to_radius: of.to_radius * (out - shift),
        ..of
    }
}

/// The locks of a swept crest: how far to the side and how far up each one
/// leaves the head, in degrees, and how long it is as a share of the crest.
const LOCKS: [(f32, f32, f32); 7] = [
    (0.0, 16.0, 1.3),
    (0.0, -8.0, 1.4),
    (42.0, 30.0, 0.95),
    (-42.0, 30.0, 0.95),
    (30.0, -14.0, 1.35),
    (-30.0, -14.0, 1.35),
    (0.0, -30.0, 1.6),
];

/// A round ball of fluff: tufts all round a ball, each in one of the twelve
/// directions that lie evenly on it.
fn pom_pom(middle: Vec3, radius: f32) -> impl Iterator<Item = Volume> {
    const NEAR: f32 = 0.525_731_1;
    const FAR: f32 = 0.850_650_8;
    // Tipped, so that no two tufts stand level and leave a flat side.
    let tipped = Turn::new(0.0, 0.4, 0.0);
    let tufts = (0..12).map(move |index| {
        let a = if index & 1 == 0 { NEAR } else { -NEAR };
        let b = if index & 2 == 0 { FAR } else { -FAR };
        let way = match index / 4 {
            0 => vec3(a, b, 0.0),
            1 => vec3(b, 0.0, a),
            _ => vec3(0.0, a, b),
        };
        Volume::ball(middle + tipped.apply(way) * (0.6 * radius), 0.46 * radius)
    });
    std::iter::once(Volume::ball(middle, 0.88 * radius)).chain(tufts)
}

fn face_sign(face: Vec3, out: Vec3) -> f32 {
    if face.dot(out) < 0.0 { -1.0 } else { 1.0 }
}

fn lump_volume(lump: &Lump, grow: f32) -> Volume {
    Volume::round(
        lump.from,
        lump.to,
        lump.radius[0] * grow,
        lump.radius[1] * grow,
    )
}

/// One tail feather: it leaves the root rising at an angle and may curl over
/// on its way to the tip.
fn tail_feather(
    root: Vec3,
    feather: &TailFeather,
    size: f32,
    swing: f32,
    rise: f32,
    thin: f32,
) -> impl Iterator<Item = Volume> {
    let curl = degrees(feather.curl);
    let steps = sqrt(feather.length * size * curl.abs() / (8.0 * CURL_STRAY)).ceil() as usize;
    let steps = steps.max(2);
    let step = feather.length * size / steps as f32;
    let outward = vec3(-cos(swing), sin(swing), 0.0);
    let across = vec3(sin(swing), cos(swing), 0.0);
    let [r0, r1, r2] = feather.width;
    let radius = move |t: f32| {
        let r = if t < 0.5 {
            mix(r0, r1, ease(t * 2.0))
        } else {
            mix(r1, r2, (t * 2.0 - 1.0) * (t * 2.0 - 1.0))
        };
        r * size
    };
    let mut from = root;
    (0..steps).map(move |index| {
        let (a, b) = (
            index as f32 / steps as f32,
            (index + 1) as f32 / steps as f32,
        );
        let middle = (a + b) * 0.5;
        let angle = rise - curl * middle * mix(middle, 1.0, 0.3);
        let to = from + (outward * cos(angle) + UP * sin(angle)) * step;
        let volume = Volume::round(from, to, radius(a), radius(b)).pressed(across, thin);
        from = to;
        volume
    })
}

#[cfg(test)]
mod tests;
