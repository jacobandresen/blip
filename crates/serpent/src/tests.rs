use super::*;

/// A snake set up mid-board, travelling right, with nothing queued.
fn running() -> Game {
    let mut g = Game::new();
    g.reset_snake();
    g
}

/// One move step as update_play() takes it: the turn comes off the queue
/// and becomes the direction.
fn step(g: &mut Game) -> Dir {
    g.cur_dir = g.take_turn();
    g.cur_dir
}

#[test]
fn holding_a_direction_does_not_fill_the_queue() {
    // Repeats of the direction already being travelled are not
    // turns, and must not push a real turn out of the queue.
    let mut g = running();
    g.queue_turn(Dir::Right);
    g.queue_turn(Dir::Right);
    g.queue_turn(Dir::Down);
    assert_eq!(step(&mut g), Dir::Down, "a real turn was crowded out by repeats");
}

#[test]
fn a_bonus_never_lands_on_the_snake_the_food_or_an_obstacle() {
    // Any of those is a bonus that cannot be taken: inside the snake
    // it is unreachable, on the food it is taken by accident, in an
    // obstacle it is a reward for dying.
    let mut g = running();
    g.sess.level = 3;          // levels past 1 have an obstacle field
    g.build_obstacles();
    for _ in 0..200 {
        g.bonus_ttl = 0.0;
        g.spawn_bonus();
        assert!(g.bonus_active(), "no bonus was placed on an almost-empty board");
        assert!(g.cell_is_free(g.bonus), "the bonus landed on the snake or an obstacle");
        assert_ne!(g.bonus, g.food, "the bonus landed on the ordinary food");
    }
}

#[test]
fn ordinary_food_never_replaces_a_bonus_that_is_still_up() {
    // spawn_food() runs on the same step a bonus can be live, and two
    // pieces on one cell is one of them silently eating the other.
    let mut g = running();
    g.spawn_bonus();
    let bonus = g.bonus;
    for _ in 0..200 {
        g.spawn_food();
        assert_ne!(g.food, bonus, "food was placed on top of the live bonus");
    }
}

#[test]
fn a_new_snake_starts_with_an_empty_queue() {
    // Turns left over from the life just lost would steer the new
    // snake on its first step, which reads as the game moving on its
    // own before the player has touched anything.
    let mut g = running();
    g.queue_turn(Dir::Down);
    g.reset_snake();
    assert_eq!(g.turns_len, 0);
    assert_eq!(step(&mut g), Dir::Right);
}
