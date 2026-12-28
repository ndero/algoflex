### New hospital location

A government is planning to build a new hospital in one of `n` cities, labelled from `0` to `n - 1`.

The cities are connected by bidirectional roads, and each road has a travel distance associated with it.

The government wants to identify a city that has the **fewest other cities reachable within a given travel-distance threshold**. This could help identify locations that are relatively isolated from other cities and may benefit from improved healthcare infrastructure.

You are given an integer `n`, representing the number of cities, and an array `edges`, where `edges[i] = [from, to, weight]` represents a bidirectional road connecting cities `from` and `to`, with a travel distance of `weight`.

You are also given an integer `k`, representing the maximum travel distance considered.

A city is considered reachable from another city if the shortest possible travel distance between them is at most `k`.

Find the city with the smallest number of other cities reachable within this distance threshold.

If multiple cities have the same smallest number of reachable cities, return the city with the greatest index.

**Example**

- **Input:**

  ```python
  n = 5
  edges = [
      [0, 1, 1],
      [1, 2, 1],
      [2, 3, 1],
      [3, 4, 1],
  ]
  k = 1
  ```

- **Output:** `4`

- **How:**

  The cities are connected in a straight line.
  With a maximum travel distance of 1:

  - City 0 can reach city 1 → 1 reachable city.
  - City 1 can reach cities 0 and 2 → 2 reachable cities.
  - City 2 can reach cities 1 and 3 → 2 reachable cities.
  - City 3 can reach cities 2 and 4 → 2 reachable cities.
  - City 4 can reach city 3 → 1 reachable city.

  Cities 0 and 4 both have the smallest number of reachable cities (1).

  Since we return the city with the greatest index when there's a tie, the answer is **city 4**.

**Constraints**

- `1 <= n <= 9`
- `0 <= from, to < n`
- `0 <= edges.length <= 11`
- `0 <= k <= 100`
