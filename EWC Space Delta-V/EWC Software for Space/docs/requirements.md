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
