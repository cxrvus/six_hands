use std::collections::BTreeMap;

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

const PLAYER_COUNT: u8 = 8;
const HAND_COUNT: u8 = 4;

enum ActionType {
	Card(Card),
	Combo(Combo),
}

struct Action {
	action_type: ActionType,
	positions: Vec<FingerPos>,
}

struct Turn {
	actions: Vec<Action>,
	equips: Vec<(FingerPos, Card)>,
	draw: Vec<Card>,
}

struct FingerPos {
	player: u8,
	hand: u8,
	index: u8,
}

struct Player {
	name: String,
	is_alive: bool,
}

struct Game {
	turns: Vec<Turn>,
	state: GameState,
}

struct GameState {
	players: Vec<Player>,
	fingers: BTreeMap<FingerPos, Option<Card>>,
	draw_pile: Vec<Card>,
	discard_pile: Vec<Card>,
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
