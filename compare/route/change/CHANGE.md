# Change: add `RouteOptions` and `shortest_from_with` (cost budget)

GIS and BIM callers often need a service area, isochrone, or evacuation reachability check ("every room or intersection within 60 metres or 5 minutes") without searching the entire network.

Add a new error variant `InvalidOptions` to `RouteError`, a public struct `RouteOptions`, and a public method `shortest_from_with` on `Network`:

```text
RouteOptions {
    max_cost: f64,
}
```

Requirements:

- Add `InvalidOptions` to `RouteError`.
- In Blood, define `@derive(Copy, Eq, Show) pub struct RouteOptions { pub max_cost: f64 = std.f64.INFINITY }` and `pub fn Network.shortest_from_with(net: Network, starts: [u32], closed: [u32], options: RouteOptions) -> ShortestTree fails { RouteError }`.
- In Rust, define `#[derive(Copy, Clone, Debug, PartialEq)] pub struct RouteOptions { pub max_cost: f64 }` and `pub fn shortest_from_with(&self, starts: &[u32], closed: &[u32], options: RouteOptions) -> Result<ShortestTree, RouteError>`.
- Keep `shortest_from` with its existing signature and behavior (equivalent to `max_cost = {inf_lit}`).
- Validation order: validate `starts` (`NodeOutOfRange`), then `closed` (`LinkOutOfRange`), then `options.max_cost`: if `options.max_cost.is_nan() || options.max_cost < 0.0`, fail with `RouteError.InvalidOptions` / `RouteError::InvalidOptions`. (`+infinity` is valid and means no limit; `0.0` and `-0.0` are valid.)
- Only paths whose total cost is `<= options.max_cost` are recorded in the returned `ShortestTree`. Nodes whose cheapest path exceeds `options.max_cost` are unreachable (`cost_to` and `path_to` return `{none_lit}`).
- When `options.max_cost == 0.0`, start nodes and nodes reachable via `0.0`-cost links remain reachable, while any node requiring positive cost is unreachable.
- Do not expand edges whose `reach > options.max_cost`, and stop searching as soon as the heap minimum exceeds `options.max_cost`.
- All canonical tie-breaking rules still apply to every reachable node.
