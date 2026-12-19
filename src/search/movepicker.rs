use crate::{
    board::{movegen::MoveGenKind, see},
    search::data::SearchData,
    types::{Move, MoveEntry, MoveList, OptionPiece, stackvec::StackVec},
};

#[derive(Debug, PartialEq, Clone, Copy)]
pub enum Stage {
    HashMove,
    FirstNoisy,
    GoodNoisy,
    Quiet,
    BadNoisy,
}

#[derive(Debug)]
pub struct MovePicker {
    moves: MoveList,
    tt_move: Option<Move>,
    stage: Stage,
    bad_noisy: StackVec<Move, 256>,
    threshold: Option<i32>,
    bad_index: usize,
    noisy_count: usize,
}

impl MovePicker {
    pub fn new(tt_move: Option<Move>, threshold: Option<i32>) -> MovePicker {
        Self {
            moves: MoveList::new(),
            tt_move,
            threshold,
            stage: if tt_move.is_some() { Stage::HashMove } else { Stage::FirstNoisy },
            bad_noisy: StackVec::new(),
            bad_index: 0,
            noisy_count: 0,
        }
    }

    pub fn stage(&self) -> Stage {
        self.stage
    }

    pub fn next(&mut self, data: &SearchData, skip_quiets: bool, ply: isize) -> Option<Move> {
        let board = &data.board;
        if self.stage == Stage::HashMove {
            self.stage = Stage::FirstNoisy;
            let tt_move = self.tt_move.unwrap();
            if (!skip_quiets || !tt_move.kind().is_quiet()) && data.board.is_legal(tt_move) {
                return Some(tt_move);
            }
        }

        if self.stage == Stage::FirstNoisy {
            board.append_moves(MoveGenKind::Noisy, &mut self.moves);
            self.remove_tt_move();
            self.score_noisy_moves(data);
            self.stage = Stage::GoodNoisy;
        }

        if self.stage == Stage::GoodNoisy {
            while !self.moves.is_empty() {
                let best_entry = self.best_entry();
                let threshold = self.threshold.unwrap_or({
                    if self.tt_move.is_some_and(|m| m.is_quiet() && self.noisy_count > 2) {
                        1
                    } else {
                        -best_entry.score / 4 + 62
                    }
                });
                if !data.board.see(best_entry.mv, threshold) {
                    self.bad_noisy.push(best_entry.mv);
                    continue;
                }

                self.noisy_count += 1;
                return Some(best_entry.mv);
            }

            if !skip_quiets {
                self.stage = Stage::Quiet;
                board.append_moves(MoveGenKind::Quiet, &mut self.moves);
                self.remove_tt_move();
                self.score_quiet_moves(data, ply);
            } else {
                self.stage = Stage::BadNoisy;
            }
        }

        if self.stage == Stage::Quiet && !skip_quiets {
            if !self.moves.is_empty() {
                return Some(self.best_entry().mv);
            }

            self.stage = Stage::BadNoisy;
        }

        // Bad Noisy
        if self.bad_index < self.bad_noisy.len() {
            let m = self.bad_noisy.get(self.bad_index);
            self.bad_index += 1;
            return Some(m);
        }

        None
    }

    fn score_noisy_moves(&mut self, data: &SearchData) {
        let threats = data.board.threats();
        for entry in self.moves.iter_mut() {
            let mv = entry.mv;
            let mut score = 0;

            // Bonus for promotions
            if mv.kind().is_queen_promotion() {
                score += 5142;
            }

            let piece = data.board.piece_at_square(mv.from());
            let to = mv.to();
            let captured = data.board.piece_at_square(mv.capture_square()).map(|e| e.kind());

            score += match captured {
                OptionPiece::Some(p) => see::value(p),
                OptionPiece::None => 0,
            };

            score += data.noisy_history.get(piece, to, captured, threats) / 9;
            entry.score = score;
        }
    }

    fn score_quiet_moves(&mut self, data: &SearchData, ply: isize) {
        let side = data.board.state.side_to_move;
        let threats = data.board.threats();

        for entry in self.moves.iter_mut() {
            let mv = entry.mv;
            let piece = data.board.piece_at_square(mv.from());
            let to = mv.to();

            entry.score = 1036 * data.quiet_history.get(threats, side, mv) / 1024
                + 1128 * data.pawn_history.get(data.board.state.keys.pawn, piece, to) / 1024
                + 1573 * data.conthistory(mv, ply, 1) / 1024
                + 1119 * data.conthistory(mv, ply, 2) / 1024
                + 1063 * data.conthistory(mv, ply, 4) / 1024
                + 9644 * data.board.is_direct_check(mv) as i32;
        }
    }

    fn best_entry(&mut self) -> MoveEntry {
        let mut best_index = 0;
        let mut best_score = i32::MIN;

        for (index, entry) in self.moves.iter().enumerate() {
            if entry.score >= best_score {
                best_score = entry.score;
                best_index = index;
            }
        }

        self.moves.remove(best_index)
    }

    fn remove_tt_move(&mut self) {
        if let Some(tt_mv) = self.tt_move
            && let Some(index) = self.moves.iter().position(|e| tt_mv == e.mv)
        {
            self.moves.remove(index);
        }
    }
}
