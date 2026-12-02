use std::collections::HashMap;
use std::time::Instant;

#[derive(Clone, Debug, PartialEq)]
pub enum StageStatus {
    Running,
    Done,
    Failed(String),
}

#[derive(Clone, Debug)]
pub struct StageEvent {
    pub name: String,
    pub tokens: u64,
    pub cost: f64,
}

#[derive(Clone, Debug)]
pub struct Stage {
    pub id: String,
    pub name: String,
    pub depth: usize,
    pub status: StageStatus,
    pub started: Instant,
    pub finished: Option<Instant>,
    pub tokens: u64,
    pub events: Vec<StageEvent>,
}

#[derive(Clone, Debug)]
pub struct LoadingContext {
    pub started: Instant,
    pub stages: Vec<Stage>,
    index: HashMap<String, usize>,
    pub total_tokens: u64,
    pub total_cost: f64,
}

#[derive(Clone, Debug)]
pub struct StageMessage {
    pub message: String,
    pub tokens: u64,
}

impl LoadingContext {
    pub fn new() -> Self {
        Self {
            started: Instant::now(),
            stages: Vec::new(),
            index: HashMap::new(),
            total_tokens: 0,
            total_cost: 0.0,
        }
    }

    fn stage_mut(&mut self, id: &str) -> &mut Stage {
        let idx = match self.index.get(id) {
            Some(&i) => i,
            None => {
                self.stages.push(Stage {
                    id: id.to_string(),
                    name: id.to_string(),
                    depth: 0,
                    status: StageStatus::Running,
                    started: Instant::now(),
                    finished: None,
                    tokens: 0,
                    events: Vec::new(),
                });
                let i = self.stages.len() - 1;
                self.index.insert(id.to_string(), i);
                i
            }
        };
        &mut self.stages[idx]
    }

    pub fn stage_started(&mut self, id: &str, parent: Option<&str>, name: &str) {
        let depth = parent
            .and_then(|p| self.index.get(p))
            .map(|&i| self.stages[i].depth + 1)
            .unwrap_or(0);
        let stage = self.stage_mut(id);
        stage.name = name.to_string();
        stage.depth = depth;
    }

    pub fn stage_done(&mut self, id: &str) {
        let stage = self.stage_mut(id);
        stage.status = StageStatus::Done;
        stage.finished = Some(Instant::now());
    }

    pub fn stage_event(&mut self, id: &str, name: &str, tokens: u64, cost: f64) {
        let stage = self.stage_mut(id);
        stage.tokens += tokens;
        stage.events.push(StageEvent { name: name.to_string(), tokens, cost });
        self.total_tokens += tokens;
        self.total_cost += cost;
    }

    pub fn fail(&mut self, message: String) {
        // Mark every still-running stage as failed so the UI shows where it stopped.
        for stage in self.stages.iter_mut().filter(|s| s.status == StageStatus::Running) {
            stage.status = StageStatus::Failed(message.clone());
            stage.finished = Some(Instant::now());
        }
    }
}
