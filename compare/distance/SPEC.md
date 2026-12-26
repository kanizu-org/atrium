# Spec: length of polylines on a sphere

Every version in this comparison follows this page. It says what goes in, what comes out and which method to use, so that a difference in speed comes from the language and the tuning, not from a different job.

## What it finds

The **great-circle length** of a polyline is the sum of the shortest distances over the surface of a sphere between each pair of neighbouring vertices. A GPS track, a flight path, a cable route or a link in a road network has such a length, and a router uses it as the cost of a link.

A sphere is a model. On the WGS 84 ellipsoid, the length of a real path differs by up to about 0.5 %. Use an ellipsoidal geodesic where that matters.

## Input

- `points`: vertices as `lat_deg`, `lon_deg` pairs in decimal degrees, latitude first. Latitude is positive to the north, longitude positive to the east. The datum is whatever the caller's data uses. The Blood version takes `transfuse.GeoCoord`, whose `height_m` is ignored and never checked.
- `radius_m`: the radius of the sphere, in metres. There is no default. For the Earth, common choices are 6,371,008.8 m (the IUGG mean radius R1) and 6,378,137 m (the semi-major axis of WGS 84, as Web Mercator uses).
- For many polylines at once, `ends`: for each polyline, the index just past its last vertex in `points`. The first polyline starts at index 0, and each next one where the one before it ends. An output slice `lengths` gets one length per polyline.

A latitude is valid from −90 to 90, ends included. A longitude is valid from −540 to 540, ends included: that takes the conventions −180 to 180 and 0 to 360, and a track in either of them unwrapped once across its seam, such as 179.9 followed by 180.1.

## Output

- One polyline: its length in metres.
- Many polylines: `lengths[i]` is the length of polyline `i` in metres.
- A polyline of no vertices or one vertex has length 0.
- Two neighbouring vertices with the same latitude and longitude, bit for bit, add exactly 0.

## Errors

Checked in this order. The first that applies is the answer.

1. `InvalidRadius`: `radius_m` is NaN, infinite, zero or below zero.
2. `BufferLengthMismatch { input_len, output_len }` (many polylines only): `lengths` does not have one entry for each entry of `ends`. `input_len` is the number of ends.
3. `BadEnds` (many polylines only): an end is below the one before it, or the last end is not the number of points. With no ends, there must be no points.
4. `InvalidCoordinate { index }`: the vertex at `index` in `points` has a latitude or longitude that is NaN, infinite or out of its valid range. `index` is the lowest such index.
5. `LengthOverflow`: a length is too large for `f64` (only with a radius near `f64.MAX`).

When an error is returned, the contents of `lengths` are unspecified.

## Method

1. Turn each degree value into radians by multiplying it by the `f64` constant `PI / 180`.
2. For neighbouring vertices `(φ1, λ1)` and `(φ2, λ2)`, with `Δλ = (lon2_deg − lon1_deg) · PI / 180` (subtract in degrees first):

   ```text
   x = cos φ2 · sin Δλ
   y = cos φ1 · sin φ2 − sin φ1 · cos φ2 · cos Δλ
   z = sin φ1 · sin φ2 + cos φ1 · cos φ2 · cos Δλ
   σ = atan2(sqrt(x² + y²), z)
   ```

   This is the spherical case of Vincenty's formula. It keeps its precision for points a millimetre apart and for points on opposite sides of the sphere, where the haversine and the law of cosines each lose digits. `Δλ` is never wrapped: sine and cosine don't need it.
3. Add the central angles `σ` of a polyline in vertex order with Neumaier's compensated sum, then multiply `sum + carry` by `radius_m` once:

   ```text
   sum = 0, carry = 0
   for each σ:
       next = sum + σ
       carry += (sum − next) + σ   if |sum| ≥ |σ|
       carry += (σ − next) + sum   otherwise
       sum = next
   length = (sum + carry) · radius_m
   ```

   A plain sum would drop a step shorter than half a unit in the last place of the running total: after 128 half turns of a unit sphere, a thousand steps of 1.5e-12 degrees each add nothing.

Both versions must use these exact steps in this order, so that the plain and the tuned version of one language agree bit for bit. Between languages, only `sin`, `cos`, `atan2` and `sqrt` may round differently.

## Accuracy

Against the exact length of the given `f64` inputs, a polyline of `m` segments must be within `1e-14 · radius_m · max(m, 1) + 2^-1074`. The last term is one unit of the smallest subnormal `f64`, for a radius so small that the length itself is subnormal, such as a quarter circle of radius `2^-1074`. Zero-length cases above must be exactly 0. The acceptance cases check both.

## Speed

Each language has two versions with the same output:

- **Plain**: first check every vertex, then compute each segment on its own, taking `sin` and `cos` of both latitudes.
- **Tuned**: check each vertex as the loop reaches it, and keep `sin φ` and `cos φ` of a vertex for the next segment, so that each vertex's latitude is turned into sine and cosine once. Errors must still come out in the order above.

Timing gives one batched call per polyline group to each version: never one call per vertex or per polyline across the C boundary.
