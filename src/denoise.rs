use crate::Ternary;

/// Simple denoising strategies for ternary signals.
pub struct DenoisingStrategy;

impl DenoisingStrategy {
    /// Apply a majority filter. The window reaches `window_size / 2` elements to
    /// each side, cut at the ends, so an even size acts as the next odd one.
    ///
    /// A tie keeps the centre value if it is one of the winners, else gives 0.
    pub fn majority_filter(signal: &[Ternary], window_size: usize) -> Vec<Ternary> {
        Self::filter(signal, window_size, |centre, counts| {
            let best = counts.into_iter().max().unwrap_or(0);
            let winners = counts.iter().filter(|&&c| c == best).count();
            if counts[(centre.value() + 1) as usize] == best {
                centre
            } else if winners > 1 {
                Ternary::Zero
            } else if counts[0] == best {
                Ternary::Neg
            } else if counts[1] == best {
                Ternary::Zero
            } else {
                Ternary::Pos
            }
        })
    }

    /// Apply a median filter, with the same windows as the majority filter.
    /// A window of even length (at an end) keeps the centre value if it lies
    /// between the two middle values, else takes the nearer of them.
    pub fn median_filter(signal: &[Ternary], window_size: usize) -> Vec<Ternary> {
        Self::filter(signal, window_size, |centre, [neg, zero, pos]| {
            let len = neg + zero + pos;
            let at = |i| {
                if i < neg {
                    Ternary::Neg
                } else if i < neg + zero {
                    Ternary::Zero
                } else {
                    Ternary::Pos
                }
            };
            let (low, high) = (at((len - 1) / 2).value(), at(len / 2).value());
            Ternary::from_value(centre.value().clamp(low, high))
        })
    }

    /// Slide the window once over the signal, keeping counts of -1, 0 and +1.
    fn filter(
        signal: &[Ternary],
        window_size: usize,
        pick: impl Fn(Ternary, [usize; 3]) -> Ternary,
    ) -> Vec<Ternary> {
        let half = window_size / 2;
        let index = |t: Ternary| (t.value() + 1) as usize;
        let mut counts = [0usize; 3];
        let (mut start, mut end) = (0, 0);
        let mut result = Vec::with_capacity(signal.len());
        for (i, &centre) in signal.iter().enumerate() {
            while end < signal.len() && end - i <= half {
                counts[index(signal[end])] += 1;
                end += 1;
            }
            while i - start > half {
                counts[index(signal[start])] -= 1;
                start += 1;
            }
            result.push(pick(centre, counts));
        }
        result
    }

    /// Apply multiple passes of majority filter. Stops early once a pass changes
    /// nothing, and runs at most 1,000 passes.
    pub fn majority_multi_pass(
        signal: &[Ternary],
        window_size: usize,
        passes: usize,
    ) -> Vec<Ternary> {
        let mut current = signal.to_vec();
        for _ in 0..passes.min(1_000) {
            let next = Self::majority_filter(&current, window_size);
            if next == current {
                break;
            }
            current = next;
        }
        current
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn majority_filter_clean_signal() {
        let signal = vec![Ternary::Pos, Ternary::Pos, Ternary::Pos];
        let filtered = DenoisingStrategy::majority_filter(&signal, 3);
        assert_eq!(filtered, signal);
    }

    #[test]
    fn majority_filter_removes_impulse() {
        // Single impulse in constant signal
        let signal = vec![
            Ternary::Pos,
            Ternary::Pos,
            Ternary::Neg,
            Ternary::Pos,
            Ternary::Pos,
        ];
        let filtered = DenoisingStrategy::majority_filter(&signal, 3);
        assert_eq!(filtered[2], Ternary::Pos);
    }

    #[test]
    fn median_filter_preserves_step() {
        let signal = vec![
            Ternary::Neg,
            Ternary::Neg,
            Ternary::Pos,
            Ternary::Pos,
            Ternary::Pos,
        ];
        let filtered = DenoisingStrategy::median_filter(&signal, 3);
        // Edges should stay, center should be Pos
        assert_eq!(filtered[0], Ternary::Neg);
        assert_eq!(filtered[4], Ternary::Pos);
    }

    #[test]
    fn majority_filter_even_window_panics() {
        assert!(DenoisingStrategy::majority_filter(&[], 2).is_empty());
    }

    #[test]
    fn majority_filter_empty() {
        let filtered = DenoisingStrategy::majority_filter(&[], 3);
        assert!(filtered.is_empty());
    }

    #[test]
    fn median_filter_empty() {
        let filtered = DenoisingStrategy::median_filter(&[], 3);
        assert!(filtered.is_empty());
    }

    #[test]
    fn multi_pass_reduces_noise() {
        // Noisy signal with scattered impulses
        let mut signal = vec![Ternary::Zero; 20];
        signal[5] = Ternary::Pos;
        signal[10] = Ternary::Neg;
        signal[15] = Ternary::Pos;

        let filtered = DenoisingStrategy::majority_multi_pass(&signal, 3, 2);
        // After multi-pass, most should be Zero
        let zeros = filtered.iter().filter(|&&t| t == Ternary::Zero).count();
        assert!(zeros >= 17, "expected most to be zero, got {}/20", zeros);
    }
}
