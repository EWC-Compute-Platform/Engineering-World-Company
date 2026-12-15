# Limitations

- Educational engineering model. It needs expert review and testing before any real use, and carries no warranty.
- It is not a model of Aalyria's or Kepler's hardware. Most inputs are assumed.
- Ideal Gaussian beam: no truncation, obscuration or beam-quality factor.
- Turbulence: constant Cn2 and plane-wave Rytov variance only. Fade depth is an input.
  Beam wander, turbulence beam spread and adaptive correction are not modelled.
- Photons per bit stands in for modulation, coding and receiver design.
- No refraction, clouds, aircraft boundary layer, acquisition or tracking dynamics.
- The sweep samples three points per input. Its closing share is not a probability.
  Where an input has equal bounds, as in the vacuum case, grid cases repeat.

# Limitations: meshquery

- Educational engineering model over synthetic data. It needs expert review and testing before
  any real use, and carries no warranty.
- It is not a model of Project Hydra or of any vendor's software. Every latency, failure rate,
  marking and record is invented.
- Access control uses two attributes (clearance level and coalition tag). There is no
  cryptography, no identity federation, no session persistence and no audit log.
- Replies carry no count of withheld records. A real system also has to close timing and
  size side channels; here the local query time is a fixed number per node.
- Links fail independently with one probability. There is no queueing, congestion, retry,
  hedging or partial-result streaming.
- Mesh routing assumes that any node relays at no cost and that path latency is the sum of
  its links.
- The query language is one optional filter (the kind of record).

# Limitations: flightguard

- Educational code with invented data. It needs expert review and testing before any real use,
  and carries no warranty. It describes no company's software or spacecraft.
- Design search: two budgets (mass and power) and one propellant relation. No thermal,
  structural, pointing, data-rate or schedule constraints. More budgets make the fronts grow.
- Command: the primary header and check field only. No segment or packet layers, no
  authentication, no encryption and no retransmission protocol. A real receiver also checks
  version, flags and virtual channel.
- Monitor: one dimension, perfect sensing, no delay, a fixed braking value. The advisor is a
  scripted stand-in and contains no learned model. RA-001 is a randomised test, not a proof.
