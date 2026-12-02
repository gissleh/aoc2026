use crate::geo::Cube;

struct Octree<T> {
    size: i32,
    nodes: Vec<Node<T>>,
    free_list: Vec<usize>,
}

impl<T> Octree<T> where T: Copy {
    pub fn new(size: i32, root_value: T) -> Self {
        Self{
            size: if size.count_ones() != 1 {
                size.next_multiple_of(2)
            } else {
                size
            },
            nodes: vec![Node::Leaf(root_value)],
            free_list: Vec::new(),
        }
    }

    fn apply_cube<F: Fn(T) -> T + Copy>(&mut self, cube: Cube<i32>, cb: F) {
        self.apply_cube_step(0, self.root_cube(), cube, cb)
    }

    fn apply_cube_step<F: Fn(T) -> T + Copy>(&mut self, index: usize, cube: Cube<i32>, selected_cube: Cube<i32>, cb: F) {
        match self.nodes[index] {
            Node::Leaf(v) => {
                if selected_cube.contains(&cube) {
                    self.nodes[index] = Node::Leaf(cb(v))
                } else {
                    self.split_node(index);
                    self.apply_cube_step(index, cube, selected_cube, cb);
                }
            },
            Node::Trunk(children) => {
                let eights = cube.split_into_eights();
                for i in 0..children.len() {
                    self.apply_cube_step(children[i], eights[i], selected_cube, cb);
                }
            }
        }
    }

    #[inline]
    fn root_cube(&self) -> Cube<i32> {
        Cube([-self.size, -self.size, -self.size], [self.size, self.size, self.size])
    }

    #[inline]
    fn split_node(&mut self, index: usize) {
        if let Node::Leaf(value) = self.nodes[index] {
            self.nodes[index] = Node::Trunk([
                self.new_node(value),
                self.new_node(value),
                self.new_node(value),
                self.new_node(value),
                self.new_node(value),
                self.new_node(value),
                self.new_node(value),
                self.new_node(value),
            ])
        }
    }

    fn collapse_node(&mut self, index: usize, value: T) {
        if let Node::Trunk(children) = self.nodes[index] {
            for child_index in children {
                self.collapse_node(child_index, value);
            }
            self.free_list.extend_from_slice(&children);
            self.nodes[index] = Node::Leaf(value);
        }
    }

    #[inline]
    fn new_node(&mut self, value: T) -> usize {
        if let Some(index) = self.free_list.pop() {
            self.nodes[index] = Node::Leaf(value);
            index
        } else {
            let index = self.nodes.len();
            self.nodes.push(Node::Leaf(value));
            index
        }
    }
}

#[derive(Clone, Copy)]
enum Node<T> {
    Leaf(T),
    Trunk([usize; 8]),
}

struct OctreeIterator<'t, T> {
    octree: &'t Octree<T>,
    current_index: usize,
    stack: Vec<(usize, Cube<i32>)>
}