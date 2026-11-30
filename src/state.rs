use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Task {
    pub text: String,
    pub done: bool,
    #[serde(default)]
    pub recurring: bool,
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
        for mut task in std::mem::take(&mut self.tasks) {
            if task.recurring {
                task.done = false;
                self.tasks.push(task);
            } else if !task.done {
                self.ghosts.push(task.text);
            }
        }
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

    pub fn move_to_top(&mut self, index: usize) -> bool {
        self.reorder(index, 0)
    }

    pub fn move_up(&mut self, index: usize) -> bool {
        index > 0 && self.reorder(index, index - 1)
    }

    pub fn move_down(&mut self, index: usize) -> bool {
        index < self.tasks.len().saturating_sub(1) && self.reorder(index, index + 2)
    }

    pub fn move_to_bottom(&mut self, index: usize) -> bool {
        self.reorder(index, self.tasks.len())
    }

    pub fn toggle_recurring(&mut self, index: usize) -> bool {
        if let Some(task) = self.tasks.get_mut(index) {
            task.recurring = !task.recurring;
            true
        } else {
            false
        }
    }
}
