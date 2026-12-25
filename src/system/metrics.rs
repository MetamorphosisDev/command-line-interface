use std::collections::VecDeque;

/// Bounded history.
///
/// Keeps at most `capacity` samples; the oldest sample is dropped when the
/// buffer is full, so memory usage stays constant no matter how long the
/// application runs.
#[derive(Debug, Clone, Default)]
pub struct History<T> {
    samples: VecDeque<T>,
    capacity: usize,
}

impl<T: Clone + Into<f64>> History<T> {
    pub fn new(capacity: usize) -> Self {
        Self {
            samples: VecDeque::new(),
            capacity: capacity.max(1),
        }
    }

    /// Adds a sample, evicting the oldest one when the bound is reached.
    pub fn push(&mut self, sample: impl Into<T>) {
        if self.samples.len() == self.capacity {
            self.samples.pop_front();
        }
        self.samples.push_back(sample.into());
    }

    /// Samples oldest-first.
    pub fn iter(&self) -> impl Iterator<Item = &T> {
        self.samples.iter()
    }

    pub fn latest(&self) -> Option<&T> {
        self.samples.back()
    }

    pub fn len(&self) -> usize {
        self.samples.len()
    }

    pub fn is_empty(&self) -> bool {
        self.samples.is_empty()
    }

    /// Mean of the most recent samples as a floating point value, or `0.0`
    /// when empty.
    pub fn average(&self, count: usize) -> f64 {
        if count == 0 || self.samples.is_empty() {
            return 0.0;
        }

        let take = count.min(self.samples.len());
        let taken = self.samples.iter().rev().take(take);

        taken.map(|value| value.clone().into()).sum::<f64>() / take as f64
    }
}

#[cfg(test)]
mod tests {
    use super::History;

    #[test]
    fn push_evicts_oldest_at_capacity() {
        let mut history = History::<i32>::new(3);

        for sample in 1..=5 {
            history.push(sample);
        }

        assert_eq!(history.len(), 3);
        assert_eq!(history.iter().copied().collect::<Vec<_>>(), vec![3, 4, 5]);
    }

    #[test]
    fn average_respects_most_recent_count() {
        let mut history = History::<i32>::new(10);

        for sample in 1..=6 {
            history.push(sample);
        }

        // Average of the 3 most recent samples (4, 5, 6).
        assert!((history.average(3) - 5.0).abs() < f64::EPSILON);
    }

    #[test]
    fn average_of_empty_is_zero() {
        let history = History::<f32>::new(4);

        assert_eq!(history.average(8), 0.0);
    }
}
