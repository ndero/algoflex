### Minimize largest total construction cost 

A construction company has been contracted to build a road consisting of several consecutive sections. Each section has an estimated construction cost.

The company wants to divide the road among `k` contractors, assigning each contractor a group of **consecutive sections**.

Each contractor must receive at least one section, and every section must be assigned to exactly one contractor.

To ensure a fair distribution of work and costs, the company wants to **minimize the largest total construction cost assigned to any single contractor**.

Given an integer array `nums`, where `nums[i]` represents the construction cost of the `i-th` road section, and an integer `k` representing the number of contractors, divide the sections among the contractors to minimize the largest total cost assigned to any contractor.

Return the minimized largest construction cost.

**Example 1**

- **Input:** `nums = [7, 2, 5, 10, 8]`, `k = 2`
- **Output:** `18`
- **Explanation:**

  There are several ways to divide the road sections between two contractors:

  - `[7, 2, 5]` and `[10, 8]` → costs are 14 and 18, largest = 18.
  - `[7, 2, 5, 10]` and `[8]` → costs are 24 and 8, largest = 24.
  - `[7, 2]` and `[5, 10, 8]` → costs are 9 and 23, largest = 23.

  The minimum possible largest construction cost is 18.

**Example 2**

- **Input:** `nums = [1, 2, 3, 4, 5]`, `k = 2`
- **Output:** `9`
- **Explanation:**

  The best division is `[1, 2, 3]` and `[4, 5]`. Their construction costs are 6 and 9, respectively. The minimum possible largest cost is 9.

**Example 3**

- **Input:** `nums = [1, 4, 4]`, `k = 3`
- **Output:** `4`
- **Explanation:**

  Each contractor receives exactly one road section: `[1]`, `[4]`, and `[4]`. The largest construction cost is 4.

**Example 4**

- **Input:** `nums = [1, 2, 3, 4, 5]`, `k = 1`
- **Output:** `15`
- **Explanation:**

  With only one contractor, all road sections must be assigned to them. The total construction cost is 15.

**Constraints**

- `1 <= nums.length <= 1000`
- `0 <= nums[i] <= 10^6`
- `1 <= k <= min(50, nums.length)`