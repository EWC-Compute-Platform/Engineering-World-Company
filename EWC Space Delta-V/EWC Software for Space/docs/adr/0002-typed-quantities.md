# ADR 0002: quantities as newtypes
Status: accepted for the experiment.
Decision: lengths, powers, ratios, rates and Cn2 are distinct types.
Why: unit mix-ups at component boundaries become compile errors.
Cost: more verbose code. Fields are public, so values are still checked by `validate`.
Open: photons per bit and extinction remain plain numbers.
