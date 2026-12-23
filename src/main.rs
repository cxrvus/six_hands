use std::{collections::BTreeMap, default};

use crate::Card::Axe;

fn main() {
	println!("Hello, world!");
}

enum Card {
	Scissors,
	Axe,
	Bomb,
	Potion,
	HandCuffs,

	PinkyFinger,
	IndexFinger,
	MiddleFinger,
	RingFinger,
	GreenThumb,
}

const MAX_HAND_COUNT: u8 = 4;
const INIT_HAND_COUNT: u8 = 2;
const FINGERS_PER_HAND: u8 = 5;

enum ActionType {
	Card(Card),
	Combo(Combo),
}

struct Action {
	action_type: ActionType,
	positions: Vec<FingerPos>,
}

struct Turn {
	player: u8,
	actions: Vec<Action>,
	equips: Vec<(FingerPos, Card)>,
	draw: Vec<Card>,
}

#[derive(PartialEq, Eq, PartialOrd, Ord)]
struct FingerPos {
	player: u8,
	hand: u8,
	finger: u8,
}

#[derive(Default)]
struct Player {
	name: String,
	is_dead: bool,
	hand_cards: Vec<Card>,
}

impl Player {
	pub fn new(name: &str) -> Self {
		Self {
			name: name.into(),
			..Default::default()
		}
	}
}

type Fingers = BTreeMap<FingerPos, Option<Card>>;

#[derive(Default)]
struct Game {
	turns: Vec<Turn>,
	players: Vec<Player>,

	game_over: bool,
	fingers: Fingers,
	draw_pile: Vec<Card>,
	discard_pile: Vec<Card>,
}

const PLAYER_NAMES: [&str; 4] = ["Heibel", "Mallmann", "Shashouri", "Laux"];

impl Game {
	pub fn play_game(&mut self) {
		// while !self.game_over {
		for id in 0..self.players.len() {
			if self.players[id].is_dead {
				self.play_turn(id as u8);
			}
		}
		// }
	}

	fn new() -> Self {
		let players = PLAYER_NAMES
			.to_vec()
			.iter()
			.map(|name| Player::new(name))
			.collect::<Vec<Player>>();

		let mut fingers = Fingers::default();

		for player in 0..players.len() as u8 {
			for hand in 0..INIT_HAND_COUNT {
				for finger in 0..FINGERS_PER_HAND {
					let pos = FingerPos {
						player,
						hand,
						finger,
					};
					fingers.insert(pos, None);
				}
			}
		}

		Self {
			players,
			fingers: todo!(),
			draw_pile: todo!(),
			..Default::default()
		}
	}

	fn play_turn(&mut self, player: u8) {
		// ACTION
		// TODO
		// EQUIP
		// TODO
		// DRAW
		let card = self.draw_pile.pop().expect("DRAW PILE EMPTY");
		self.players[player as usize].hand_cards.push(card);
	}
}

enum Combo {
	Axe,
}

struct ComboSpec {
	combo: Combo,
	max_per_hand: u8,
	count: u8,
	card: Card,
}

const COMBOS: [ComboSpec; 1] = [ComboSpec {
	combo: Combo::Axe,
	max_per_hand: 2,
	count: 3,
	card: Card::Axe,
}];

struct CardStock {
	card: Card,
	prevalence: u8,
}

const CARDS: [CardStock; 1] = [CardStock {
	card: Axe,
	prevalence: 20,
}];
