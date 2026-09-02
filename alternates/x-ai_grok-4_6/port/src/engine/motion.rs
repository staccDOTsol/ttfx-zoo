use crate::utils::geometry::Coord;

#[derive(Clone, Debug)]
pub struct Waypoint {
    pub coord: Coord,
}

#[derive(Clone, Debug)]
pub struct Path {
    pub waypoints: Vec<Waypoint>,
    pub speed: f64,
    pub active: bool,
}

impl Path {
    pub fn new(speed: f64) -> Self {
        Self {
            waypoints: Vec::new(),
            speed,
            active: false,
        }
    }

    pub fn new_waypoint(&mut self, coord: Coord) {
        self.waypoints.push(Waypoint { coord });
    }
}

#[derive(Clone, Debug)]
pub struct Motion {
    pub current_coord: Coord,
    pub paths: Vec<Path>,
    pub active_path: Option<usize>,
}

impl Motion {
    pub fn new(coord: Coord) -> Self {
        Self {
            current_coord: coord,
            paths: Vec::new(),
            active_path: None,
        }
    }

    pub fn new_path(&mut self, speed: f64) -> &mut Path {
        self.paths.push(Path::new(speed));
        let i = self.paths.len() - 1;
        &mut self.paths[i]
    }

    pub fn activate_path(&mut self, index: usize) {
        if index < self.paths.len() {
            self.active_path = Some(index);
            self.paths[index].active = true;
            if let Some(wp) = self.paths[index].waypoints.first() {
                self.current_coord = wp.coord;
            }
        }
    }

    pub fn step(&mut self) {
        let Some(pi) = self.active_path else {
            return;
        };
        if pi >= self.paths.len() {
            return;
        }
        if let Some(wp) = self.paths[pi].waypoints.last() {
            self.current_coord = wp.coord;
        }
    }
}
