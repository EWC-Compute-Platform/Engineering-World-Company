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
