use crate::base::data::agent_config::{AgentConfig, MovementConfig};
use crate::base::data::needs::NeedsConfig;
use crate::base::goap::{self, Action, Goal, Plan, PlanStep, SearchLimits, WorldState};
use crate::base::smart_objects::SmartObject;
use godot::classes::CharacterBody3D;
use godot::obj::Gd;
use godot::prelude::Vector3;
use rand::Rng;
use std::collections::{HashMap, HashSet};

/// Everything an agent needs from the outside world during one tick.
pub struct TickContext<'a> {
	pub objects: &'a [SmartObject],
	pub object_keys: Vec<String>,
	pub config: &'a AgentConfig,
	pub needs_config: &'a NeedsConfig,
	pub inverted: &'a HashSet<String>,
	pub need_keys: &'a HashSet<String>,
	pub debug: bool,
}

/// High-level behavior of an agent between plans.
#[derive(Debug, Clone, Copy)]
enum AgentState {
	/// No plan; will select a goal and plan on the next tick.
	Idle,
	/// Executing the MoveTo step at `step` of the current plan.
	Moving { step: usize },
	/// Executing the Interact step at `step` of the current plan.
	Interacting { step: usize, elapsed: f32 },
	/// No goal could be planned, wandering pointlessly.
	Wandering { target: Vector3, timeout: f32 },
}

/// One NPC: its motives, its current goal/plan and the plan-execution state.
pub struct Agent {
	pub name: String,
	pub node: Gd<CharacterBody3D>,
	/// Need values (0..100) plus any other tracked properties (SkillXP).
	pub needs: WorldState,
	state: AgentState,
	current_goal: Option<Goal>,
	plan: Option<Plan>,
	replan_timer: f32,
	wander_cooldown: f32,
	heartbeat: f32,
	stuck_timer: f32,
	last_position: Vector3,
	/// Critical needs that currently have no available plan (Social with
	/// nobody around), with a remaining suppression time. Interrupts are not
	/// fired for these, otherwise the agent would thrash between interrupting
	/// for an unsatisfiable need and re-planning a fallback goal.
	unplannable: HashMap<String, f32>,
}

impl Agent {
	pub fn new(node: Gd<CharacterBody3D>, needs_config: &NeedsConfig) -> Self {
		let name = node.get_name().to_string();
		let spawn_position = node.get_position();
		let mut needs = WorldState::new();

		for need in &needs_config.needs {
			let start = needs_config
				.starting_values
				.get(need)
				.copied()
				.unwrap_or(needs_config.thresholds.goal);
			needs.set(need, start);
		}

		Agent {
			name,
			node,
			needs,
			state: AgentState::Idle,
			current_goal: None,
			plan: None,
			replan_timer: 0.0,
			wander_cooldown: 0.0,
			heartbeat: 0.0,
			stuck_timer: 0.0,
			last_position: spawn_position,
			unplannable: HashMap::new(),
		}
	}

	/// Advances the NPC by `dt` seconds: decays needs, re-evaluates goals and
	/// executes the current plan step.
	pub fn tick(&mut self, dt: f32, ctx: &TickContext) {
		self.decay_needs(dt, ctx);
		self.apply_area_effects(dt, ctx.objects);
		self.replan_timer += dt;
		if self.wander_cooldown > 0.0 {
			self.wander_cooldown -= dt;
		}
		for remaining in self.unplannable.values_mut() {
			*remaining -= dt;
		}
		self.unplannable.retain(|_, remaining| *remaining > 0.0);

		// Debug heartbeat: position + state, so stuck movement is visible.
		if ctx.debug {
			self.heartbeat += dt;
			if self.heartbeat >= 2.0 {
				self.heartbeat = 0.0;
				let position = self.node.get_position();
				let velocity = self.node.get_velocity();
				let state = match &self.state {
					AgentState::Idle => "Idle".to_string(),
					AgentState::Moving { step } => format!("Moving({step})"),
					AgentState::Interacting { step, elapsed } => format!("Interacting({step}, {elapsed:.1}s)"),
					AgentState::Wandering { .. } => "Wandering".to_string(),
				};
				self.log(
					ctx,
					format!(
						"[hb] pos=({:.1}, {:.1}, {:.1}) vel=({:.1}, {:.1}, {:.1}) {} | {}",
							position.x,
							position.y,
							position.z,
							velocity.x,
							velocity.y,
							velocity.z,
							state,
							self.needs.format_properties()
						),
					);
			}
		}

		let goals = goap::goal::generate_goals(&self.needs, ctx.needs_config, ctx.inverted);

		self.check_interrupts(&goals, ctx);

		let state = self.state;
		match state {
			AgentState::Idle => self.on_idle(&goals, ctx),
			AgentState::Moving { step } => self.on_moving(step, ctx, dt),
			AgentState::Interacting { step, elapsed } => self.on_interacting(step, elapsed, ctx, dt),
			AgentState::Wandering { target, timeout } => self.on_wandering(target, timeout, ctx, dt),
		}
	}

	// ---------------------------------------------------------------- Needs

	/// Needs drift toward their bad direction (normal: down, inverted: up).
	fn decay_needs(&mut self, dt: f32, ctx: &TickContext) {
		for need in &ctx.needs_config.needs {
			let rate = ctx
				.needs_config
				.reduce_modifiers
				.get(need)
				.copied()
				.unwrap_or(0.0);
			let inverted = ctx.inverted.contains(need);
			let delta = if inverted { rate } else { -rate } * dt;
			self.needs.add(need, delta);
			self.needs.clamp(need, 0.0, 100.0);
		}
	}

	/// Passive world effects ([Stat]Emitter) apply regardless of what
	/// the NPC is doing, scaled by proximity inside the object's radius.
	fn apply_area_effects(&mut self, dt: f32, objects: &[SmartObject]) {
		if objects.is_empty() {
			return;
		}
		let position = self.node.get_position();

		for object in objects {
			if object.area_effects.is_empty() || object.area_radius <= 0.0 {
				continue;
			}
			let distance = position.distance_to(object.position);
			if distance >= object.area_radius {
				continue;
			}

			for effect in &object.area_effects {
				let strength = match effect.mode.as_str() {
					"proximity" => (1.0 - distance / object.area_radius).max(0.0),
					_ => 1.0,
				};
				self.apply_effect(&effect.property, effect.base_rate * strength * dt);
			}
		}
	}

	/// Applies a property delta; needs are clamped to 0..100, everything else
	/// (SkillXP) accumulates freely.
	fn apply_effect(&mut self, property: &str, delta: f32) {
		self.needs.add(property, delta);
	}

	// ------------------------------------------------------------ interrupts

	/// Hard-interrupts the plan when a critical goal outranks the current one:
	/// a need crossing its critical threshold (a bursting bladder) beats
	/// any merely-urgent pursuit, but if the current goal is itself critical it
	/// finishes first (no ping-ponging between two emergencies). Soft-switches
	/// goals on the replan timer when another need becomes clearly more urgent.
	fn check_interrupts(&mut self, goals: &[Goal], ctx: &TickContext) {
		if let Some(top) = goals.first() {
			let current = self.current_goal.as_ref();
			let current_critical = current.map(|g| g.critical).unwrap_or(false);

			if self.plan.is_some()
				&& top.critical
				&& !current_critical
				&& current.map(|g| g.need != top.need).unwrap_or(true)
				// A critical need with no available plan (Social with nobody
				// around) must not interrupt forever; it is suppressed until its
				// cooldown expires and planning is retried.
				&& !self.unplannable.contains_key(&top.need)
			{
				self.log(ctx, format!("CRITICAL: {} — dropping plan", top.describe()));
				self.clear_plan();
				return;
			}
		}

		if self.plan.is_some() && self.replan_timer >= ctx.config.planner.replan_interval {
			self.replan_timer = 0.0;
			if let (Some(top), Some(current)) = (goals.first(), &self.current_goal) {
				if top.need != current.need
					&& top.critical == current.critical
					&& top.urgency > current.urgency + ctx.config.planner.urgency_margin
				{
					self.log(ctx, format!("goal switch: {} is more urgent than {}", top.describe(), current.describe()));
					self.clear_plan();
				}
			}
		}
	}

	fn clear_plan(&mut self) {
		self.plan = None;
		self.current_goal = None;
		self.state = AgentState::Idle;
	}

	// -------------------------------------------------------------- planning

	/// Idle: try to plan the most urgent goal (strict, then relaxed), skipping
	/// needs that are known to be unplannable. If nothing can be planned,
	/// wander like a Sim with nothing to do.
	fn on_idle(&mut self, goals: &[Goal], ctx: &TickContext) {
		for goal in goals {
			if let Some(plan) = self.plan_goal(goal, ctx) {
				self.adopt_plan(plan, ctx);
				return;
			} else if goal.critical {
				// Remember unsatisfiable critical needs so they stop
				// interrupting the fallback goal the agent commits to.
				self.log(ctx, format!("no plan available for critical {}, suppressing interrupts", goal.need));
				self.unplannable.insert(goal.need.clone(), UNPLANNABLE_COOLDOWN);
			}
		}

		if self.wander_cooldown <= 0.0 {
			let position = self.node.get_position();
			let mut rng = rand::rng();
			let angle = rng.random_range(0.0..std::f32::consts::TAU);
			let distance = rng.random_range(3.0..ctx.config.wander.radius.max(5.0));
			let target = position
				+ Vector3::new(angle.cos(), 0.0, angle.sin()) * distance;

			self.state = AgentState::Wandering { target, timeout: ctx.config.wander.timeout };
			self.log(ctx, format!("nothing plannable, wandering to ({:.1}, {:.1})", target.x, target.z));
		}
	}

	/// Plans for one goal: full plan first, "improve by 10" fallback second.
	fn plan_goal(&self, goal: &Goal, ctx: &TickContext) -> Option<Plan> {
		let actions = self.build_actions(ctx);
		let limits = SearchLimits {
			max_depth: ctx.config.planner.max_depth,
			max_expansions: ctx.config.planner.max_expansions,
		};
		let start = self.build_planning_state(ctx);

		if let Some(plan) = goap::find_plan(&start, &actions, goal, &limits, ctx.need_keys, ctx.config.movement.speed) {
			return Some(plan);
		}

		let relaxed = goal.relaxed(&self.needs);
		goap::find_plan(&start, &actions, &relaxed, &limits, ctx.need_keys, ctx.config.movement.speed)
			.map(|plan| Plan { goal: goal.clone(), ..plan })
	}

	/// Snapshots the current world into a planner state: needs, position and
	/// which objects the NPC is already standing at (so no useless MoveTo).
	fn build_planning_state(&self, ctx: &TickContext) -> WorldState {
		let mut state = WorldState::new();
		for need in ctx.need_keys {
			state.set(need, self.needs.get(need));
		}

		let position = self.node.get_position();

		for object in ctx.objects {
			if !object.has_interactions() {
				continue;
			}
			let distance = horizontal_distance(position, object.position);
			let range = object.max_interaction_range();
			if distance <= range {
				state.set_at(&object.name);
			}
		}
		state
	}

	/// One MoveTo per smart object plus one action per advertised interaction.
	fn build_actions(&self, ctx: &TickContext) -> Vec<Action> {
		let mut actions = Vec::new();
		for (index, object) in ctx.objects.iter().enumerate() {
			if !object.has_interactions() {
				continue;
			}
			actions.push(Action::move_to(index, &object.name, object.position));
			for (interaction_index, def) in object.interactions.iter().enumerate() {
				actions.push(Action::interact(index, interaction_index, &object.name, def));
			}
		}
		actions
	}

	fn adopt_plan(&mut self, plan: Plan, ctx: &TickContext) {
		self.log(ctx, format!("new plan: {}", plan.describe(&ctx.object_keys)));
		self.replan_timer = 0.0;
		self.current_goal = Some(plan.goal.clone());

		self.state = match plan.steps.first() {
			Some(PlanStep::MoveTo { .. }) => AgentState::Moving { step: 0 },
			Some(PlanStep::Interact { .. }) => AgentState::Interacting { step: 0, elapsed: 0.0 },
			None => AgentState::Idle,
		};
		self.plan = Some(plan);
	}

	// ------------------------------------------------------------ execution

	fn on_moving(&mut self, step: usize, ctx: &TickContext, dt: f32) {
		// Extract step info without holding a borrow on self.plan, since
		// move_towards below mutates the node.
		let extracted = self.plan.as_ref().and_then(|plan| match plan.steps.get(step) {
			Some(PlanStep::MoveTo { object }) => Some((*object, arrival_range(plan, step + 1, ctx))),
			_ => None,
		});

		let Some((object_index, arrival)) = extracted else {
			if self.plan.is_some() {
				self.advance(step, ctx);
			} else {
				self.clear_plan();
			}
			return;
		};

		let Some(object) = ctx.objects.get(object_index) else {
			self.clear_plan();
			return;
		};

		let distance = self.move_towards(object.position, &ctx.config.movement, dt);

		// Stuck detection: if the body barely moves while walking (wedged
		// against geometry), drop the plan and cool off before trying again.
		// The threshold is relative to the expected per-frame displacement so
		// normal walking at any frame rate never counts as stuck.
		let position = self.node.get_position();
		let expected_step = ctx.config.movement.speed * dt;
		if position.distance_to(self.last_position) < expected_step * 0.25 {
			self.stuck_timer += dt;
		} else {
			self.stuck_timer = 0.0;
		}
		self.last_position = position;

		if self.stuck_timer >= STUCK_TIMEOUT {
			self.log(ctx, format!("stuck while walking to {}, giving up", object.name));
			self.stuck_timer = 0.0;
			self.wander_cooldown = ctx.config.wander.cooldown;
			self.clear_plan();
			return;
		}

		if distance <= arrival {
			self.log(ctx, format!("arrived at {}", object.name));
			self.advance(step, ctx);
		}
	}

	fn on_interacting(&mut self, step: usize, elapsed: f32, ctx: &TickContext, dt: f32) {
		// Extract everything the plan knows without holding a borrow on self.plan,
		// since applying effects below mutates self.needs.
		let extracted = self.plan.as_ref().and_then(|plan| match plan.steps.get(step) {
			Some(PlanStep::Interact { object, interaction, .. }) => {
				Some((plan.goal.condition.clone(), *object, *interaction))
			}
			_ => None,
		});

		let Some((goal_condition, object_index, interaction_index)) = extracted else {
			if self.plan.is_some() {
				self.advance(step, ctx);
			} else {
				self.clear_plan();
			}
			return;
		};

		let Some(object) = ctx.objects.get(object_index) else {
			self.clear_plan();
			return;
		};
		let Some(def) = object.interactions.get(interaction_index) else {
			self.clear_plan();
			return;
		};

		// Drifted away (pushed by physics)? Re-plan.
		let distance = horizontal_distance(self.node.get_position(), object.position);
		if distance > def.range + 1.5 {
			self.log(ctx, "lost contact with the object, re-planning".to_string());
			self.clear_plan();
			return;
		}

		        for (property, rate) in &def.per_second {
		            self.apply_effect(property, rate * dt);
		            if ctx.need_keys.contains(property) {
		                self.needs.clamp(property, 0.0, 100.0);
		            }
		        }
		        self.stay_grounded(&ctx.config.movement, dt);

		let elapsed = elapsed + dt;

		// Intermediate interactions exist to unlock the next planned interaction
		// (sleep just long enough to satisfy Work's Energy precondition),
		// so they complete as soon as that interaction's preconditions hold.
		// Only meaningful for next steps that actually have preconditions to
		// unlock; chained copies of the same goal-serving interaction must run
		// their full course instead.
		let unlock_next = next_interact_preconditions(self.plan.as_ref(), step, ctx)
			.map(|preconditions| {
				!preconditions.is_empty()
					&& preconditions.iter().all(|c| c.to_condition().is_satisfied(&self.needs))
			})
			.unwrap_or(false);

		let goal_satisfied = goal_condition.is_satisfied(&self.needs);
		let stop = def.stop_when.iter().any(|c| c.to_condition().is_satisfied(&self.needs));
		let timed_out = elapsed >= def.max_time;

		if goal_satisfied || unlock_next || stop || timed_out {
			self.log(
				ctx,
				format!(
					"finished {} ({:.1}s){}",
					def.name,
					elapsed,
					if stop { " (stop condition)" } else { "" }
				),
			);
			self.advance(step, ctx);
		} else {
			self.state = AgentState::Interacting { step, elapsed };
		}
	}

	fn on_wandering(&mut self, target: Vector3, timeout: f32, ctx: &TickContext, dt: f32) {
		        let distance = self.move_towards(target, &ctx.config.movement, dt);
		let timeout = timeout - dt;

		if distance <= 0.5 || timeout <= 0.0 {
			self.wander_cooldown = ctx.config.wander.cooldown;
			self.state = AgentState::Idle;
		} else {
			self.state = AgentState::Wandering { target, timeout };
		}
	}

	/// Moves to the next plan step, or finishes the plan.
	fn advance(&mut self, step: usize, ctx: &TickContext) {
		let Some(plan) = &self.plan else {
			self.clear_plan();
			return;
		};

		match plan.steps.get(step + 1) {
			Some(PlanStep::MoveTo { .. }) => self.state = AgentState::Moving { step: step + 1 },
			Some(PlanStep::Interact { .. }) => self.state = AgentState::Interacting { step: step + 1, elapsed: 0.0 },
			None => {
				self.log(
					ctx,
					format!("plan complete, needs: {}", self.needs.format_properties()),
				);
				self.clear_plan();
			}
		}
	}

	// ------------------------------------------------------------- movement

	/// Walks horizontally toward `target`, keeping gravity working. Returns the
	/// remaining horizontal distance.
	fn move_towards(&mut self, target: Vector3, movement: &MovementConfig, dt: f32) -> f32 {
		let position = self.node.get_position();
		let distance = horizontal_distance(position, target);

		let vx = if distance > 0.001 {
			(target.x - position.x) / distance * movement.speed
		} else {
			0.0
		};
		let vz = if distance > 0.001 {
			(target.z - position.z) / distance * movement.speed
		} else {
			0.0
		};

		let vy = self.vertical_velocity(movement, dt);
		self.apply_velocity(Vector3::new(vx, vy, vz));
		distance
	}

	/// Stands still while staying glued to the floor.
	fn stay_grounded(&mut self, movement: &MovementConfig, dt: f32) {
		let vy = self.vertical_velocity(movement, dt);
		self.apply_velocity(Vector3::new(0.0, vy, 0.0));
	}

	fn vertical_velocity(&mut self, movement: &MovementConfig, dt: f32) -> f32 {
		if self.node.is_on_floor() {
			-0.1 // Slight downward bias keeps the floor contact stable.
		} else {
			self.node.get_velocity().y - movement.gravity * dt
		}
	}

	fn apply_velocity(&mut self, velocity: Vector3) {
		let mut body = self.node.clone();
		body.set_velocity(velocity);
		let _ = body.move_and_slide();
	}

	fn log(&self, ctx: &TickContext, message: String) {
		if ctx.debug {
			godot::global::godot_print!("[Gail] {}: {}", self.name, message);
		}
	}
}

/// Horizontal (XZ-plane) distance between two points.
fn horizontal_distance(a: Vector3, b: Vector3) -> f32 {
	let dx = b.x - a.x;
	let dz = b.z - a.z;
	(dx * dx + dz * dz).sqrt()
}

/// Precondition list of the first interaction step after `step`, if any.
/// This is what intermediate steps are working toward.
fn next_interact_preconditions<'a>(
	plan: Option<&'a Plan>,
	step: usize,
	ctx: &'a TickContext<'a>,
) -> Option<&'a Vec<crate::base::data::interactions::ConditionDef>> {
	let plan = plan?;
	let (object, interaction) = plan.steps[step + 1..]
		.iter()
		.find_map(|s| match s {
			PlanStep::Interact { object, interaction, .. } => Some((*object, *interaction)),
			_ => None,
		})?;

	Some(
		ctx.objects
			.get(object)?
			.interactions
			.get(interaction)?
			.preconditions
			.as_ref(),
	)
}

/// Distance at which the MoveTo step at `step` counts as arrived: the range
/// of the interaction that follows it, plus padding for the NPC's own
/// collision radius, the body stops at the physical contact distance, so a
/// range equal to it could never be reached.
fn arrival_range(plan: &Plan, step: usize, ctx: &TickContext) -> f32 {
	match plan.steps.get(step) {
		Some(PlanStep::Interact { object, interaction, .. }) => ctx
			.objects
			.get(*object)
			.and_then(|o| o.interactions.get(*interaction))
			.map(|i| i.range + ARRIVAL_PADDING)
			.unwrap_or(DEFAULT_ARRIVAL),
		_ => DEFAULT_ARRIVAL,
	}
}

/// Safety margin over the interaction range for counting as arrived.
const ARRIVAL_PADDING: f32 = 1.0;
const DEFAULT_ARRIVAL: f32 = 4.0;
/// Seconds without meaningful movement before a MoveTo is considered stuck
/// (wedged against collision geometry) and the plan is dropped.
const STUCK_TIMEOUT: f32 = 3.0;
/// How long an unplannable critical need suppresses interrupts before the
/// agent retries planning for it.
const UNPLANNABLE_COOLDOWN: f32 = 10.0;
