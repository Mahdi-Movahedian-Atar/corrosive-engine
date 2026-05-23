use corrosive_ecs_core_macro::Component;
use corrosive_position::comp::Position;
use glam::Vec2;
use std::collections::{HashMap, HashSet, VecDeque};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point2D {
    pub x: f32,
    pub y: f32,
}

impl Point2D {
    pub fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }

    pub fn from_position(position: &Position) -> Self {
        let loc = position.global_position();
        Self { x: loc.x, y: loc.y }
    }

    pub fn to_vec(&self) -> Vec2 {
        Vec2::new(self.x, self.y)
    }
}

#[derive(Debug, Clone)]
pub struct Triangle2D {
    pub vertices: [Point2D; 3],
    pub neighbors: [Option<usize>; 3],
    pub center: Point2D,
}

impl Triangle2D {
    pub fn new(v0: Point2D, v1: Point2D, v2: Point2D) -> Self {
        let center = Point2D::new((v0.x + v1.x + v2.x) / 3.0, (v0.y + v1.y + v2.y) / 3.0);

        Self {
            vertices: [v0, v1, v2],
            neighbors: [None, None, None],
            center,
        }
    }

    pub fn contains_point(&self, point: Point2D) -> bool {
        let v0 = self.vertices[0];
        let v1 = self.vertices[1];
        let v2 = self.vertices[2];

        let d1 = sign(point, v0, v1);
        let d2 = sign(point, v1, v2);
        let d3 = sign(point, v2, v0);

        let has_neg = (d1 < 0.0) || (d2 < 0.0) || (d3 < 0.0);
        let has_pos = (d1 > 0.0) || (d2 > 0.0) || (d3 > 0.0);

        !(has_neg && has_pos)
    }

    pub fn get_edge(&self, edge_idx: usize) -> (Point2D, Point2D) {
        match edge_idx {
            0 => (self.vertices[0], self.vertices[1]),
            1 => (self.vertices[1], self.vertices[2]),
            2 => (self.vertices[2], self.vertices[0]),
            _ => panic!("Invalid edge index"),
        }
    }
}

fn sign(p1: Point2D, p2: Point2D, p3: Point2D) -> f32 {
    (p1.x - p3.x) * (p2.y - p3.y) - (p2.x - p3.x) * (p1.y - p3.y)
}

#[derive(Debug, Clone, Component)]
pub struct NavigationMesh {
    pub triangles: Vec<Triangle2D>,
    pub vertices: Vec<Point2D>,
    pub spatial_index: HashMap<i32, Vec<usize>>,
    pub cell_size: f32,
}

impl NavigationMesh {
    /// Creates a navigation mesh from positive (walkable) and negative (hole) arrays
    ///
    /// # Arguments
    /// * `positive_arrays` - Array of polygons representing walkable areas
    /// * `negative_arrays` - Array of polygons representing holes (non-walkable)
    /// * `cell_size` - Size of spatial index cells for optimization
    pub fn from_positive_negative(
        positive_arrays: &[Vec<Vec2>],
        negative_arrays: &[Vec<Vec2>],
        cell_size: f32,
    ) -> Self {
        // Step 1: Convert all positive polygons to simple polygons
        let mut all_polygons = Vec::new();

        for positive in positive_arrays {
            let polygon = Self::polygon_to_points(positive);
            all_polygons.push(polygon);
        }

        // Step 2: Create holes by subtracting negative polygons
        let mut final_polygons = Vec::new();

        for positive_polygon in all_polygons {
            let subtracted = Self::subtract_polygons(&positive_polygon, negative_arrays);
            final_polygons.extend(subtracted);
        }

        // Step 3: Triangulate all resulting polygons
        let mut all_triangles = Vec::new();
        for polygon in final_polygons {
            let triangles = Self::triangulate_polygon(&polygon);
            all_triangles.extend(triangles);
        }

        // Step 4: Create navigation mesh
        let mut navmesh = NavigationMesh {
            triangles: all_triangles,
            vertices: Vec::new(),
            spatial_index: HashMap::new(),
            cell_size,
        };

        navmesh.build_neighbors();
        navmesh.build_spatial_index();
        navmesh.collect_vertices();

        navmesh
    }

    // Convert Vec<Vec2> to Vec<Point2D>
    fn polygon_to_points(polygon: &[Vec2]) -> Vec<Point2D> {
        polygon.iter().map(|v| Point2D::new(v.x, v.y)).collect()
    }

    // Subtract holes from a polygon using ear clipping with holes
    fn subtract_polygons(polygon: &[Point2D], holes: &[Vec<Vec2>]) -> Vec<Vec<Point2D>> {
        let mut result_polygons = vec![polygon.to_vec()];

        for hole in holes {
            let hole_points = Self::polygon_to_points(hole);
            let mut new_polygons = Vec::new();

            for poly in &result_polygons {
                if Self::polygon_contains_polygon(poly, &hole_points) {
                    let subtracted = Self::subtract_single_hole(poly, &hole_points);
                    new_polygons.extend(subtracted);
                } else {
                    new_polygons.push(poly.clone());
                }
            }

            result_polygons = new_polygons;
        }

        result_polygons
    }

    // Check if one polygon contains another
    fn polygon_contains_polygon(outer: &[Point2D], inner: &[Point2D]) -> bool {
        for point in inner {
            if !Self::point_in_polygon(point, outer) {
                return false;
            }
        }
        true
    }

    // Check if point is inside polygon using ray casting
    fn point_in_polygon(point: &Point2D, polygon: &[Point2D]) -> bool {
        let mut inside = false;
        let mut j = polygon.len() - 1;

        for i in 0..polygon.len() {
            let xi = polygon[i].x;
            let yi = polygon[i].y;
            let xj = polygon[j].x;
            let yj = polygon[j].y;

            let intersect = ((yi > point.y) != (yj > point.y))
                && (point.x < (xj - xi) * (point.y - yi) / (yj - yi) + xi);

            if intersect {
                inside = !inside;
            }
            j = i;
        }

        inside
    }

    // Subtract a single hole from a polygon using ear clipping algorithm
    fn subtract_single_hole(polygon: &[Point2D], hole: &[Point2D]) -> Vec<Vec<Point2D>> {
        // Find a point in the hole that can connect to the outer polygon
        if let Some(connection) = Self::find_connection_point(polygon, hole) {
            // Create a polygon with a cut to the hole
            let mut cut_polygon = Vec::new();

            // Add outer polygon up to connection point
            let (outer_idx, hole_idx, outer_point, hole_point) = connection;

            // Build the cut polygon (outer -> hole -> back to outer)
            for i in 0..=outer_idx {
                cut_polygon.push(polygon[i]);
            }
            cut_polygon.push(hole_point);

            // Add hole vertices in order
            for i in 0..hole.len() {
                cut_polygon.push(hole[(hole_idx + i) % hole.len()]);
            }
            cut_polygon.push(hole_point);

            // Continue with outer polygon
            for i in outer_idx..polygon.len() {
                cut_polygon.push(polygon[i]);
            }

            // Clean up colinear points
            vec![Self::remove_colinear_points(&cut_polygon)]
        } else {
            // Fallback: just return the original polygon
            vec![polygon.to_vec()]
        }
    }

    // Find a point to connect outer polygon to hole
    fn find_connection_point(
        polygon: &[Point2D],
        hole: &[Point2D],
    ) -> Option<(usize, usize, Point2D, Point2D)> {
        let mut best_distance = f32::INFINITY;
        let mut best_pair = None;

        for (outer_idx, outer_point) in polygon.iter().enumerate() {
            for (hole_idx, hole_point) in hole.iter().enumerate() {
                let distance = Self::distance(outer_point, hole_point);

                // Check if line between points is inside both polygons
                if distance < best_distance
                    && Self::line_inside_polygon(outer_point, hole_point, polygon)
                    && Self::line_inside_polygon(outer_point, hole_point, hole)
                {
                    best_distance = distance;
                    best_pair = Some((outer_idx, hole_idx, *outer_point, *hole_point));
                }
            }
        }

        best_pair
    }

    fn distance(p1: &Point2D, p2: &Point2D) -> f32 {
        let dx = p1.x - p2.x;
        let dy = p1.y - p2.y;
        (dx * dx + dy * dy).sqrt()
    }

    fn line_inside_polygon(p1: &Point2D, p2: &Point2D, polygon: &[Point2D]) -> bool {
        let steps = 20;
        for i in 0..=steps {
            let t = i as f32 / steps as f32;
            let point = Point2D::new(p1.x + t * (p2.x - p1.x), p1.y + t * (p2.y - p1.y));

            if !Self::point_in_polygon(&point, polygon) {
                return false;
            }
        }
        true
    }

    fn remove_colinear_points(polygon: &[Point2D]) -> Vec<Point2D> {
        let mut result = Vec::new();

        for i in 0..polygon.len() {
            let prev = polygon[(i + polygon.len() - 1) % polygon.len()];
            let curr = polygon[i];
            let next = polygon[(i + 1) % polygon.len()];

            // Check if points are colinear
            let area =
                (curr.x - prev.x) * (next.y - prev.y) - (curr.y - prev.y) * (next.x - prev.x);

            if area.abs() > 0.0001 {
                result.push(curr);
            }
        }

        result
    }

    // Triangulate a polygon using ear clipping algorithm
    fn triangulate_polygon(polygon: &[Point2D]) -> Vec<Triangle2D> {
        if polygon.len() < 3 {
            return Vec::new();
        }

        let mut vertices: Vec<Point2D> = polygon.to_vec();
        let mut triangles = Vec::new();
        let mut indices: Vec<usize> = (0..vertices.len()).collect();

        while indices.len() > 3 {
            let mut ear_found = false;

            for i in 0..indices.len() {
                let prev = indices[(i + indices.len() - 1) % indices.len()];
                let curr = indices[i];
                let next = indices[(i + 1) % indices.len()];

                let p_prev = vertices[prev];
                let p_curr = vertices[curr];
                let p_next = vertices[next];

                // Check if triangle is convex and contains no other vertices
                if Self::is_convex(p_prev, p_curr, p_next)
                    && !Self::triangle_contains_vertices(&vertices, &indices, prev, curr, next)
                {
                    triangles.push(Triangle2D::new(p_prev, p_curr, p_next));
                    indices.remove(i);
                    ear_found = true;
                    break;
                }
            }

            if !ear_found {
                break;
            }
        }

        if indices.len() == 3 {
            triangles.push(Triangle2D::new(
                vertices[indices[0]],
                vertices[indices[1]],
                vertices[indices[2]],
            ));
        }

        triangles
    }

    fn is_convex(p1: Point2D, p2: Point2D, p3: Point2D) -> bool {
        let cross = (p2.x - p1.x) * (p3.y - p1.y) - (p3.x - p1.x) * (p2.y - p1.y);
        cross > 0.0
    }

    fn triangle_contains_vertices(
        vertices: &[Point2D],
        indices: &[usize],
        prev: usize,
        curr: usize,
        next: usize,
    ) -> bool {
        let p_prev = vertices[prev];
        let p_curr = vertices[curr];
        let p_next = vertices[next];

        for &idx in indices {
            if idx == prev || idx == curr || idx == next {
                continue;
            }

            if Self::point_in_triangle(&vertices[idx], p_prev, p_curr, p_next) {
                return true;
            }
        }

        false
    }

    fn point_in_triangle(point: &Point2D, a: Point2D, b: Point2D, c: Point2D) -> bool {
        let sign1 = Self::sign(*point, a, b);
        let sign2 = Self::sign(*point, b, c);
        let sign3 = Self::sign(*point, c, a);

        let has_neg = (sign1 < 0.0) || (sign2 < 0.0) || (sign3 < 0.0);
        let has_pos = (sign1 > 0.0) || (sign2 > 0.0) || (sign3 > 0.0);

        !(has_neg && has_pos)
    }

    fn sign(p1: Point2D, p2: Point2D, p3: Point2D) -> f32 {
        (p1.x - p3.x) * (p2.y - p3.y) - (p2.x - p3.x) * (p1.y - p3.y)
    }

    fn get_edge(&self, tri_idx: usize, edge_idx: usize) -> (Point2D, Point2D) {
        let triangle = &self.triangles[tri_idx];
        match edge_idx {
            0 => (triangle.vertices[0], triangle.vertices[1]),
            1 => (triangle.vertices[1], triangle.vertices[2]),
            2 => (triangle.vertices[2], triangle.vertices[0]),
            _ => panic!("Invalid edge index"),
        }
    }

    fn collect_vertices(&mut self) {
        let mut vertex_set = HashSet::new();
        for triangle in &self.triangles {
            for vertex in &triangle.vertices {
                let key = (vertex.x as i32, vertex.y as i32);
                vertex_set.insert(key);
            }
        }

        self.vertices.clear();
        for (x, y) in vertex_set {
            self.vertices.push(Point2D::new(x as f32, y as f32));
        }
    }
    pub fn new(cell_size: f32) -> Self {
        Self {
            triangles: Vec::new(),
            vertices: Vec::new(),
            spatial_index: HashMap::new(),
            cell_size,
        }
    }

    pub fn from_triangles(triangles: Vec<Triangle2D>, cell_size: f32) -> Self {
        let mut navmesh = Self {
            triangles,
            vertices: Vec::new(),
            spatial_index: HashMap::new(),
            cell_size,
        };

        navmesh.build_neighbors();
        navmesh.build_spatial_index();
        navmesh
    }

    fn build_neighbors(&mut self) {
        for i in 0..self.triangles.len() {
            for edge_i in 0..3 {
                if self.triangles[i].neighbors[edge_i].is_some() {
                    continue;
                }

                let (a, b) = self.triangles[i].get_edge(edge_i);

                for j in 0..self.triangles.len() {
                    if i == j {
                        continue;
                    }

                    for edge_j in 0..3 {
                        let (c, d) = self.triangles[j].get_edge(edge_j);

                        if (a == c && b == d) || (a == d && b == c) {
                            self.triangles[i].neighbors[edge_i] = Some(j);
                            self.triangles[j].neighbors[edge_j] = Some(i);
                            break;
                        }
                    }
                }
            }
        }
    }

    fn build_spatial_index(&mut self) {
        for (idx, triangle) in self.triangles.iter().enumerate() {
            let center = &triangle.center;
            let cell_x = (center.x / self.cell_size).floor() as i32;
            let cell_y = (center.y / self.cell_size).floor() as i32;
            let key = (cell_x << 16) | (cell_y & 0xFFFF);

            self.spatial_index
                .entry(key)
                .or_insert_with(Vec::new)
                .push(idx);
        }
    }

    pub fn find_triangle(&self, point: Point2D) -> Option<usize> {
        let cell_x = (point.x / self.cell_size).floor() as i32;
        let cell_y = (point.y / self.cell_size).floor() as i32;
        let key = (cell_x << 16) | (cell_y & 0xFFFF);

        if let Some(candidates) = self.spatial_index.get(&key) {
            for &idx in candidates {
                if self.triangles[idx].contains_point(point) {
                    return Some(idx);
                }
            }
        }

        for (idx, triangle) in self.triangles.iter().enumerate() {
            if triangle.contains_point(point) {
                return Some(idx);
            }
        }

        None
    }

    pub fn find_path(&self, start: Point2D, end: Point2D) -> Option<Vec<Point2D>> {
        let start_tri = self.find_triangle(start)?;
        let end_tri = self.find_triangle(end)?;

        if start_tri == end_tri {
            return Some(vec![start, end]);
        }

        let mut open_set = VecDeque::new();
        let mut came_from: HashMap<usize, usize> = HashMap::new();
        let mut g_score: HashMap<usize, f32> = HashMap::new();
        let mut f_score: HashMap<usize, f32> = HashMap::new();

        open_set.push_back(start_tri);
        g_score.insert(start_tri, 0.0);
        f_score.insert(start_tri, self.heuristic(start_tri, end_tri));

        while let Some(current) = open_set.pop_front() {
            if current == end_tri {
                return self.reconstruct_path(came_from, current, start, end);
            }

            for &neighbor in self.triangles[current].neighbors.iter().flatten() {
                let tentative_g =
                    g_score[&current] + self.distance_between_triangles(current, neighbor);

                if tentative_g < *g_score.get(&neighbor).unwrap_or(&f32::INFINITY) {
                    came_from.insert(neighbor, current);
                    g_score.insert(neighbor, tentative_g);
                    f_score.insert(neighbor, tentative_g + self.heuristic(neighbor, end_tri));

                    if !open_set.contains(&neighbor) {
                        open_set.push_back(neighbor);
                    }
                }
            }

            // Sort by f_score (simplified - use priority queue in production)
            open_set
                .make_contiguous()
                .sort_by(|a, b| f_score[a].partial_cmp(&f_score[b]).unwrap());
        }

        None
    }

    fn heuristic(&self, tri_a: usize, tri_b: usize) -> f32 {
        let center_a = self.triangles[tri_a].center;
        let center_b = self.triangles[tri_b].center;

        let dx = center_a.x - center_b.x;
        let dy = center_a.y - center_b.y;
        (dx * dx + dy * dy).sqrt()
    }

    fn distance_between_triangles(&self, tri_a: usize, tri_b: usize) -> f32 {
        self.heuristic(tri_a, tri_b)
    }

    fn reconstruct_path(
        &self,
        came_from: HashMap<usize, usize>,
        current: usize,
        start: Point2D,
        end: Point2D,
    ) -> Option<Vec<Point2D>> {
        let mut path = Vec::new();
        let mut current_tri = current;

        path.push(end);

        while let Some(&prev) = came_from.get(&current_tri) {
            path.push(self.get_edge_center(prev, current_tri));
            current_tri = prev;
        }

        path.push(start);
        path.reverse();

        // Smooth the path
        Some(self.smooth_path(path))
    }

    fn get_edge_center(&self, tri_a: usize, tri_b: usize) -> Point2D {
        // Find shared edge between two triangles
        for edge_i in 0..3 {
            if let Some(neighbor) = self.triangles[tri_a].neighbors[edge_i] {
                if neighbor == tri_b {
                    let (v0, v1) = self.triangles[tri_a].get_edge(edge_i);
                    return Point2D::new((v0.x + v1.x) / 2.0, (v0.y + v1.y) / 2.0);
                }
            }
        }

        self.triangles[tri_a].center
    }

    fn smooth_path(&self, path: Vec<Point2D>) -> Vec<Point2D> {
        if path.len() <= 2 {
            return path;
        }

        let mut smoothed = Vec::new();
        smoothed.push(path[0]);

        let mut current = 0;
        while current < path.len() - 1 {
            let mut furthest = current + 1;

            for i in (current + 2..path.len()).rev() {
                if self.line_of_sight(path[current], path[i]) {
                    furthest = i;
                    break;
                }
            }

            smoothed.push(path[furthest]);
            current = furthest;
        }

        smoothed
    }

    pub fn line_of_sight(&self, p1: Point2D, p2: Point2D) -> bool {
        // Quick bounds check
        let min_x = p1.x.min(p2.x);
        let max_x = p1.x.max(p2.x);
        let min_y = p1.y.min(p2.y);
        let max_y = p1.y.max(p2.y);

        // Get cells that the line passes through using Bresenham's line algorithm
        let cells = self.get_cells_along_line(p1, p2);

        for cell_key in cells {
            if let Some(triangle_indices) = self.spatial_index.get(&cell_key) {
                for &tri_idx in triangle_indices {
                    let triangle = &self.triangles[tri_idx];

                    // Check boundary edges of this triangle
                    for i in 0..3 {
                        // Only check edges that are boundaries (no neighbor)
                        if triangle.neighbors[i].is_none() {
                            let edge_start = triangle.vertices[i];
                            let edge_end = triangle.vertices[(i + 1) % 3];

                            // Quick AABB check
                            let edge_min_x = edge_start.x.min(edge_end.x);
                            let edge_max_x = edge_start.x.max(edge_end.x);
                            let edge_min_y = edge_start.y.min(edge_end.y);
                            let edge_max_y = edge_start.y.max(edge_end.y);

                            if max_x < edge_min_x
                                || min_x > edge_max_x
                                || max_y < edge_min_y
                                || min_y > edge_max_y
                            {
                                continue;
                            }

                            if self.lines_intersect(p1, p2, edge_start, edge_end) {
                                return false;
                            }
                        }
                    }
                }
            }
        }

        true
    }

    fn get_cells_along_line(&self, p1: Point2D, p2: Point2D) -> Vec<i32> {
        let mut cells = Vec::new();

        let x1 = (p1.x / self.cell_size) as i32;
        let y1 = (p1.y / self.cell_size) as i32;
        let x2 = (p2.x / self.cell_size) as i32;
        let y2 = (p2.y / self.cell_size) as i32;

        let dx = (x2 - x1).abs();
        let dy = (y2 - y1).abs();
        let sx = if x1 < x2 { 1 } else { -1 };
        let sy = if y1 < y2 { 1 } else { -1 };
        let mut err = dx - dy;

        let mut x = x1;
        let mut y = y1;

        while x != x2 || y != y2 {
            cells.push((x << 16) | (y & 0xFFFF));
            let e2 = 2 * err;
            if e2 > -dy {
                err -= dy;
                x += sx;
            }
            if e2 < dx {
                err += dx;
                y += sy;
            }
        }

        cells.push((x2 << 16) | (y2 & 0xFFFF));
        cells
    }

    pub fn lines_intersect(&self, p1: Point2D, p2: Point2D, p3: Point2D, p4: Point2D) -> bool {
        // Get orientations
        // Quick bounding box check
        if p1.x.max(p2.x) < p3.x.min(p4.x)
            || p3.x.max(p4.x) < p1.x.min(p2.x)
            || p1.y.max(p2.y) < p3.y.min(p4.y)
            || p3.y.max(p4.y) < p1.y.min(p2.y)
        {
            return false;
        }

        let o1 = self.orientation(p1, p2, p3);
        let o2 = self.orientation(p1, p2, p4);
        let o3 = self.orientation(p3, p4, p1);
        let o4 = self.orientation(p3, p4, p2);

        // General case
        if o1 != o2 && o3 != o4 {
            return true;
        }

        // Special collinear cases
        if o1 == 0 && self.on_segment(p1, p3, p2) {
            return true;
        }
        if o2 == 0 && self.on_segment(p1, p4, p2) {
            return true;
        }
        if o3 == 0 && self.on_segment(p3, p1, p4) {
            return true;
        }
        if o4 == 0 && self.on_segment(p3, p2, p4) {
            return true;
        }

        false
    }

    /// Calculate orientation of ordered triplet (p, q, r)
    /// Returns:
    /// 0 -> collinear
    /// 1 -> clockwise
    /// 2 -> counterclockwise
    fn orientation(&self, p: Point2D, q: Point2D, r: Point2D) -> i32 {
        let val = (q.y - p.y) * (r.x - q.x) - (q.x - p.x) * (r.y - q.y);

        if val == 0.0 {
            0 // Collinear
        } else if val > 0.0 {
            1 // Clockwise
        } else {
            2 // Counterclockwise
        }
    }

    /// Check if point q lies on segment pr
    fn on_segment(&self, p: Point2D, q: Point2D, r: Point2D) -> bool {
        q.x <= p.x.max(r.x) && q.x >= p.x.min(r.x) && q.y <= p.y.max(r.y) && q.y >= p.y.min(r.y)
    }
}

#[derive(Debug, Clone, Component)]
pub struct NavMeshAgent {
    pub position: Point2D,
    pub target: Option<Point2D>,
    pub path: Vec<Point2D>,
    pub speed: f32,
    pub current_path_index: usize,
}

impl NavMeshAgent {
    pub fn new(position: Point2D, speed: f32) -> Self {
        Self {
            position,
            target: None,
            path: Vec::new(),
            speed,
            current_path_index: 0,
        }
    }

    pub fn set_target(&mut self, target: Point2D, navmesh: &NavigationMesh) {
        if let Some(path) = navmesh.find_path(self.position, target) {
            self.path = path;
            self.target = Some(target);
            self.current_path_index = 1; // Skip start point
        }
    }

    pub fn update(&mut self, delta_time: f32, navmesh: &NavigationMesh) {
        if self.path.is_empty() || self.current_path_index >= self.path.len() {
            return;
        }

        let target_point = self.path[self.current_path_index];
        let direction = Vec2::new(
            target_point.x - self.position.x,
            target_point.y - self.position.y,
        );
        let distance = direction.length();

        if distance < 0.1 {
            // Reached current waypoint
            self.current_path_index += 1;

            if self.current_path_index >= self.path.len() {
                self.path.clear();
                self.target = None;
            }
        } else {
            // Move towards waypoint
            let step = self.speed * delta_time;
            let movement = direction.normalize() * step.min(distance);
            self.position.x += movement.x;
            self.position.y += movement.y;
        }
    }

    //todo: debug
    /*pub fn draw_debug(&self, renderer: &mut Renderer2D) {
        // Draw path
        for i in 0..self.path.len().saturating_sub(1) {
            let p1 = self.path[i];
            let p2 = self.path[i + 1];
            renderer.draw_line(p1, p2, Vec4::new(0.0, 1.0, 0.0, 1.0));
        }

        // Draw agent
        renderer.draw_circle(self.position, 10.0, Vec4::new(1.0, 0.0, 0.0, 1.0));
    }*/
}
