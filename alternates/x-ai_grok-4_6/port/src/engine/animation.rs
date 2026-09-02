use crate::utils::graphics::ColorPair;

#[derive(Clone, Debug)]
pub struct Frame {
    pub symbol: String,
    pub duration: u32,
    pub colors: ColorPair,
}

#[derive(Clone, Debug)]
pub struct Scene {
    pub scene_id: String,
    pub is_looping: bool,
    pub frames: Vec<Frame>,
    pub frame_index: usize,
    pub hold: u32,
    pub complete: bool,
}

impl Scene {
    pub fn new(scene_id: impl Into<String>) -> Self {
        Self {
            scene_id: scene_id.into(),
            is_looping: false,
            frames: Vec::new(),
            frame_index: 0,
            hold: 0,
            complete: false,
        }
    }

    pub fn add_frame(&mut self, symbol: impl Into<String>, duration: u32, colors: ColorPair) {
        self.frames.push(Frame {
            symbol: symbol.into(),
            duration,
            colors,
        });
    }

    pub fn step(&mut self) {
        if self.frames.is_empty() {
            self.complete = true;
            return;
        }
        if self.hold == 0 {
            self.hold = self.frames[self.frame_index].duration.max(1);
        }
        if self.hold > 0 {
            self.hold -= 1;
        }
        if self.hold == 0 {
            if self.frame_index + 1 < self.frames.len() {
                self.frame_index += 1;
                self.hold = self.frames[self.frame_index].duration.max(1);
            } else if self.is_looping {
                self.frame_index = 0;
                self.hold = self.frames[0].duration.max(1);
            } else {
                self.complete = true;
            }
        }
    }

    pub fn current_symbol(&self) -> &str {
        self.frames
            .get(self.frame_index)
            .map(|f| f.symbol.as_str())
            .unwrap_or("")
    }
}

#[derive(Clone, Debug)]
pub struct Animation {
    pub no_color: bool,
    pub use_xterm_colors: bool,
    pub scenes: Vec<Scene>,
    pub active_scene: Option<usize>,
    pub current_symbol: String,
}

impl Animation {
    pub fn new(symbol: String) -> Self {
        Self {
            no_color: false,
            use_xterm_colors: false,
            scenes: Vec::new(),
            active_scene: None,
            current_symbol: symbol,
        }
    }

    pub fn new_scene(&mut self, scene_id: impl Into<String>) -> &mut Scene {
        self.scenes.push(Scene::new(scene_id));
        let i = self.scenes.len() - 1;
        &mut self.scenes[i]
    }

    pub fn activate_scene(&mut self, index: usize) {
        if index < self.scenes.len() {
            self.active_scene = Some(index);
            self.scenes[index].complete = false;
            self.scenes[index].frame_index = 0;
            self.scenes[index].hold = 0;
        }
    }

    pub fn step_animation(&mut self) {
        if let Some(i) = self.active_scene {
            self.scenes[i].step();
            self.current_symbol = self.scenes[i].current_symbol().to_string();
        }
    }

    pub fn active_scene_is_complete(&self) -> bool {
        match self.active_scene {
            Some(i) => self.scenes.get(i).map(|s| s.complete).unwrap_or(true),
            None => true,
        }
    }
}
