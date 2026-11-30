use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Task {
    pub text: String,
    pub done: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Stream {
    pub date: String,
    pub tasks: Vec<Task>,
    pub ghosts: Vec<String>,
}

impl Stream {
    pub fn new(today: &str) -> Self {
        Self {
            date: today.into(),
            tasks: Vec::new(),
            ghosts: Vec::new(),
        }
    }

    pub fn rollover(&mut self, today: &str) -> bool {
        if self.date.as_str() >= today {
            return false;
        }
        self.ghosts.extend(
            self.tasks
                .drain(..)
                .filter(|task| !task.done)
                .map(|task| task.text),
        );
        self.date = today.into();
        true
    }

    /// `insertion` is a gap in the original list, from 0 through len.
    pub fn reorder(&mut self, from: usize, insertion: usize) -> bool {
        if from >= self.tasks.len() || insertion > self.tasks.len() {
            return false;
        }
        let to = if insertion > from {
            insertion - 1
        } else {
            insertion
        };
        if from == to {
            return false;
        }
        let task = self.tasks.remove(from);
        self.tasks.insert(to, task);
        true
    }
}
