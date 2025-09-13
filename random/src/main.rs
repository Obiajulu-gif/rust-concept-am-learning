use rand::seq::SliceRandom;
use rand::{rng, Rng};

#[derive(Debug, Clone, Copy)]
enum Suit {
    Clubs,
    Spades,
    Hearts,
    Diamonds,
}

#[derive(Debug, Clone, Copy)]
enum Rank {
    Two,
    Three,
    Four,
    Five,
    Six,
    Seven,
    Eight,
    Nine,
    Ten,
    Jack,
    Queen,
    King,
    Ace,
    Joker,
}

#[derive(Debug)]
struct Card {
    rank: Rank,
    suit: Option<Suit>,
}

#[derive(Debug)]
struct Deck {
    cards: Vec<Card>,
}

impl Deck {
    fn new() -> Self {
        let mut cards = Vec::with_capacity(52);
        for &suit in &[Suit::Clubs, Suit::Diamonds, Suit::Hearts, Suit::Spades] {
            for &rank in &[
                Rank::Two,
                Rank::Three,
                Rank::Four,
                Rank::Five,
                Rank::Six,
                Rank::Seven,
                Rank::Eight,
                Rank::Nine,
                Rank::Ten,
                Rank::Jack,
                Rank::Queen,
                Rank::King,
                Rank::Ace,
            ] {
                cards.push(Card {
                    rank,
                    suit: Some(suit),
                });
            }
        }
        Self { cards }
    }

    fn shuffle(&mut self) {
        let mut my_rng = rng();
        self.cards.shuffle(&mut my_rng)
    }

    fn insert_jokers(&mut self) {
        let mut my_rng = rng();
        let len = self.cards.len();
        for _ in 0..2 {
            let idx = my_rng.random_range(0..=len);
            self.cards.insert(
                idx,
                Card {
                    rank: Rank::Joker,
                    suit: None,
                },
            );
        }
    }

    fn delete_random_card(&mut self) {
        let mut my_rng = rand::rng();
        if my_rng.random_bool(0.65) && !self.cards.is_empty() {
            let idx = my_rng.random_range(0..self.cards.len());
            self.cards.remove(idx);
        }
    }
}

fn main() {
    let mut deck = Deck::new();
    deck.shuffle();
    deck.insert_jokers();

    for _ in 0..10 {
        deck.delete_random_card();
    }
    println!("{:#?}", deck.cards.len());
}
