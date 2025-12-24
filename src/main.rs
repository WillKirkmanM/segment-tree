use std::fmt::Debug;

#[derive(Debug)]
pub struct SegmentTree<T, F> {
    tree: Vec<T>,
    n: usize,
    op: F,       // The binary operation (e.g., |a, b| a + b)
    identity: T, // The identity element (e.g., 0 for sum, INFINITY for min)
}

impl<T, F> SegmentTree<T, F>
where
    T: Clone + Copy + Debug,
    F: Fn(T, T) -> T,
{
    /// Constructs a new SegmentTree from a given slice.
    /// `op` is the combination function (associative).
    /// `identity` is the neutral element for the operation.
    pub fn new(data: &[T], op: F, identity: T) -> Self {
        let n = data.len();
        let mut tree = vec![identity; 2 * n];

        // 1. Initialise leaves (stored in the second half of the array)
        for (i, &item) in data.iter().enumerate() {
            tree[n + i] = item;
        }

        // 2. Build internal nodes (working backwards from n-1 to 1)
        for i in (1..n).rev() {
            tree[i] = op(tree[2 * i], tree[2 * i + 1]);
        }

        SegmentTree {
            tree,
            n,
            op,
            identity,
        }
    }

    /// Updates the value at `index` (0-based) to `value`.
    /// Time Complexity: O(log n)
    pub fn update(&mut self, mut index: usize, value: T) {
        assert!(index < self.n, "Index out of bounds");
        
        // Move to the leaf position in the tree array
        index += self.n;
        self.tree[index] = value;

        // Move upwards to the root, updating parents
        while index > 1 {
            index /= 2;
            self.tree[index] = (self.op)(self.tree[2 * index], self.tree[2 * index + 1]);
        }
    }

    /// Queries the range [l, r) (inclusive start, exclusive end).
    /// Time Complexity: O(log n)
    pub fn query(&self, mut l: usize, mut r: usize) -> T {
        assert!(l <= r && r <= self.n, "Invalid range");

        let mut res_l = self.identity;
        let mut res_r = self.identity;

        // Shift indices to leaf positions
        l += self.n;
        r += self.n;

        while l < r {
            // If l is odd, it's the right child of its parent, so include it
            // and move to the next subtree to the right.
            if l % 2 == 1 {
                res_l = (self.op)(res_l, self.tree[l]);
                l += 1;
            }

            // If r is odd, the range ends before the right child of parent (r/2),
            // so we must include the left child (r-1).
            if r % 2 == 1 {
                r -= 1;
                res_r = (self.op)(self.tree[r], res_r);
            }

            // Move to parent level
            l /= 2;
            r /= 2;
        }

        (self.op)(res_l, res_r)
    }
}

fn main() {
    let nums = vec![1, 2, 3, 4, 5, 6, 7, 8];
    
    // Create a Sum Segment Tree
    // Identity for sum is 0
    // Operation is addition
    let mut st_sum = SegmentTree::new(&nums, |a, b| a + b, 0);

    // Query sum of range [2, 6) -> indices 2, 3, 4, 5 -> 3 + 4 + 5 + 6 = 18
    println!("Sum [2, 6): {}", st_sum.query(2, 6)); // Output: 18

    // Update index 2 (value 3) to 10
    st_sum.update(2, 10);
    
    // New query: 10 + 4 + 5 + 6 = 25
    println!("Sum [2, 6) after update: {}", st_sum.query(2, 6)); // Output: 25
}