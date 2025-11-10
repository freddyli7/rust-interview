/// You are given an array height[] of length n, where each element represents the height of a vertical line drawn on the x-axis at that index.
/// The goal is to find two lines that together with the x-axis form a container that holds the most water.

/// Optimal Solution: Two-Pointer Approach (O(n))
/// Two pointers (left and right) start at both ends of the vector.
/// Compute the current area.
/// Move the shorter pointer inward to try finding a taller height.
/// Keep track of the maximum area found.

fn max_area(height: Vec<i32>) -> i32 {
    // left starts from index 0 of height array
    let mut left = 0usize;
    // right starts from the last index of height array
    let mut right: usize = height.len() - 1;
    let mut max_area = 0i32;

    // keep left < right
    while left < right {
        // current width
        let width = (right - left) as i32;
        // current height
        let h = height[left].min(height[right]);
        // current area
        let area = width * h;
        if area > max_area {
            max_area = area
        }

        // move whoever is shorter inward
        if height[left] < height[right] {
            left += 1;
        } else {
            right -= 1;
        }
    }
    max_area
}

#[test]
fn test_most_water() {
    let v = vec![1, 8, 6, 2, 5, 4, 8, 3, 7];
    dbg!(max_area(v));
}
