# Requirements: linkbudget 0.2

These are EWC's own requirements for this component. They are not any vendor's.

| ID | Requirement | Verified by |
|---|---|---|
| REQ-001 | Free-space collection loss follows ideal Gaussian-beam propagation | `req001_*` |
| REQ-002 | Non-physical inputs return a typed error and no result | `req002_*` |
| REQ-003 | Uncertain inputs produce a margin range, not only one number | `req003_*` |
| REQ-004 | The same interface serves atmospheric and vacuum links | `req004_*` |
| REQ-005 | Margin responds to data rate, so a scheduler can trade rate for margin | `req005_*` |
| REQ-006 | Published flight-test figures can be cross-checked | `req006_*` |
| REQ-007 | The turbulence regime can be flagged for an assumed Cn2 | `req007_*` |
| REQ-008 | Margin can be tabulated against range, with the sweep band, for plotting and scheduling | `req008_*` |

# Requirements: meshquery 0.1

These are EWC's own requirements for this component. They are not any programme's.

| ID | Requirement | Verified by |
|---|---|---|
| MQ-001 | Only records the requester may read, and that match the query, leave a node | `mq001_*` |
| MQ-002 | Denial is decided at the node, and the reply carries no count of withheld records | `mq002_*` |
| MQ-003 | Replies later than the deadline are excluded and reported as timed out | `mq003_*` |
| MQ-004 | Every node has exactly one status: answered, timed out or unreachable | `mq004_*` |
| MQ-005 | A failed direct link is routed around by the fastest surviving path | `mq005_*` |
| MQ-006 | The same seed gives the same result | `mq006_*` |
| MQ-007 | A partial answer says it is partial and reports its coverage | `mq007_*` |
| MQ-008 | Simulated coverage matches a closed form for direct routing | `mq008_*` |

# Requirements: flightguard 0.1

These are EWC's own requirements for this component. They are not any company's.

| ID | Requirement | Verified by |
|---|---|---|
| SD-001 | A returned design covers its electrical loads | `sd001_*` |
| SD-002 | The fast search gives the same best mass as checking every combination | `sd002_*` |
| SD-003 | The same input gives the same design | `sd003_*` |
| SD-004 | A budget that cannot close returns no design | `sd004_*` |
| CM-001 | Identifiers outside their bit fields cannot be constructed | `cm001_*` |
| CM-002 | Header fields sit at the bit positions of CCSDS 232.0-B | `cm002_*` |
| CM-003 | A frame for another spacecraft is rejected | `cm003_*` |
| CM-004 | A pre-flight check compares ground and flight addressing end to end | `cm004_*` |
| CM-005 | A frame with any single bit flipped is rejected | `cm005_*` |
| RA-001 | With a correct vehicle model, no advisor output takes the vehicle past the margin | `ra001_*` |
| RA-002 | The unguarded advisor does pass the boundary, so the test can fail | `ra002_*` |
| RA-003 | A wrong braking value defeats the monitor, and the test shows it | `ra003_*` |
| RA-004 | The stopping distance includes the effect of acting once per period | `ra004_*` |
