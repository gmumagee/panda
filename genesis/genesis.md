\# Delivery network clearinghouse — founding plan summary



\*Compiled July 23, 2026. This reflects decisions and open questions as discussed to date — treat legal and financial sections as a factual map of the landscape, not legal or financial advice, and confirm anything load-bearing with actual counsel before acting on it.\*



\## 1. Concept and mission



A delivery marketplace \*\*clearinghouse\*\*, not an employer. The platform connects independent drivers selling delivery services to people who need deliveries made — it facilitates and processes transactions but does not direct the work.



The founding goal is explicitly \*\*not profit maximization\*\*: the mission is for ordinary drivers to keep most of the money they generate, and for users to see clear, transparent market pricing rather than opaque platform-set fares. Scope is a general, mixed marketplace (not a single vertical like food or freight), launching in one city rather than a single neighborhood.



\## 2. Core marketplace mechanism



\*\*Not a live auction.\*\* Drivers set a standing \*\*rate card\*\* — a personal pricing formula — while marked active. The system matches incoming requests against active drivers' rate cards; drivers are not reactively bidding against each other in real time.



\*\*Progressive information disclosure.\*\* Before a match, drivers see only anonymized job details (pickup/dropoff zone, general item type, distance) — enough to price the job. Full details (customer name, order number, exact location) are revealed only to the driver who is actually matched. This mirrors how rideshare apps withhold exact addresses until a ride is accepted, extended one step earlier.



\*\*Request lifecycle:\*\*

1\. Request submitted → user sees a price estimate (conditioned on their selected quality tier, not a blended market-wide average)

2\. Offered to the top-ranked active, qualifying driver

3\. Driver accepts or declines

4\. \*\*Accepted, in range:\*\* auto-confirmed and charged

5\. \*\*Accepted, above the estimate range:\*\* requires manual user approval

6\. \*\*Declined:\*\* offer moves to the next qualifying driver

7\. \*\*No qualifying drivers at the requested tier:\*\* user is prompted to step down a tier, with an explicit approval message, e.g. \*"No Verified/Premium drivers are available. John X, a Standard driver, has accepted your delivery request. Approve?"\*

8\. \*\*No one accepts:\*\* request expires



\*\*Charging:\*\* authorize at driver confirmation, capture on delivery completion (photo/proof of delivery), not at bid-win — so a no-show or expired request never touches the customer's money.



\## 3. Trust and quality tiers (QoS)



| Tier | Cost to driver | Requirements | Purpose |

|---|---|---|---|

| Standard | Free | None beyond basic signup | Maximize driver liquidity fast — the entry funnel |

| Verified / Premium | $25, self-funded | Background check + insurance verification | Access to higher-paying, quality-gated jobs |



\- Verified/Premium is \*\*opt-in\*\*, pursued by drivers \*after\* they're already active and have seen there's real volume — not a barrier at signup.

\- The $25 is recouped through a \*\*$5 bonus on each of the driver's next 5 completed deliveries\*\* — full recoupment requires the driver to actually stay and work. If a driver leaves after 2 deliveries, the driver absorbs the unrecovered $15, not the platform — capping platform exposure automatically.

\- Background checks and insurance verification must be built into the system; users can filter/require a tier before a driver is even visible to their request.

\- FCRA consent and disclosure requirements apply to background checks regardless of who pays for them.



\## 4. Legal structure and classification



\*\*Independent contractor positioning.\*\* Several design choices — drivers set their own rate cards (not platform-set pricing), drivers can decline any job, no exclusivity requirement, drivers own their vehicles, no company-set schedule — map favorably across the common-law control test, the federal economic-reality test, and notably align closely with California's \*\*Prop 22\*\* statutory safe harbor (employee status only triggers if the company sets hours, forces acceptance, or restricts working elsewhere; Prop 22 was upheld as constitutional by the California Supreme Court in July 2024).



\*\*Open risk, not fully resolved by design:\*\* in ABC-test states, the "prong B" test (work must be outside the company's usual course of business) is structurally hard for any company whose core business \*is\* the matching itself — this is the same doctrine that has challenged Uber and DoorDash, and no amount of control-disclaiming fully escapes it. Needs jurisdiction-specific employment counsel before scaling into ABC-test states.



\*\*Corporate structure: Delaware Public Benefit Corporation (PBC).\*\* Chosen over a driver cooperative (preserves the ability to raise capital for city-by-city expansion) and over a nonprofit (501(c)(3) exemption is a real doctrinal long-shot for a marketplace with direct for-profit competitors like Uber and DoorDash, due to the commerciality and private-benefit doctrines).



\*\*Charter commitments (high transparency):\*\*

\- A specific, concrete public benefit statement — driver earnings retention and transparent market pricing — written into the certificate of incorporation, since that's the language the board's legal balancing duty attaches to.

\- Reporting upgraded from Delaware's statutory default (biennial, stockholders-only) to \*\*annual and public\*\*.

\- Any change affecting driver take-home economics (broader than just the literal fee line, to close obvious loopholes) triggers a \*\*60-day comment window\*\* followed by a \*\*90-day implementation window\*\*, with a requirement to publish a response to material comments. (Still to finalize: whether these windows are sequential — \~150 days total — or overlapping; how vendor cost pass-throughs are handled without a rigid multi-month lag.)

\- These provisions belong in the certificate of incorporation / bylaws with a high amendment bar, not a website policy, so they survive leadership changes.



\*\*Known limitation, worth being clear-eyed about:\*\* Delaware's PBC balancing duty is enforceable almost entirely by \*stockholders\* holding at least 2% of outstanding shares — third parties (drivers, customers) have no standing to sue over it. As a solo founder holding most or all early equity, the charter's transparency and notice provisions are, practically speaking, the real accountability mechanism — not the balancing duty itself.



\## 5. Technical architecture



\*\*Matching/dispatch engine is isolated from the client apps\*\*, connected only through a defined contract:

\- \*\*Commands\*\* (synchronous): submit request, set rate card, accept/decline — app calls engine, waits for response.

\- \*\*Events\*\* (asynchronous, pushed): job offers, match confirmations, status updates — engine pushes to the app the moment something changes. Must be a real push mechanism (WebSocket/native push), not polling, or dispatch latency creeps back in.



The engine owns: driver active status, rate cards, QoS tier, the request state machine, ranking logic, and atomic accept resolution (first valid accept wins a database row lock — a standard, well-understood pattern, not a hard concurrency problem). Apps own UI, auth, camera, and GPS capture — the engine receives a location, it doesn't compute one.



Payments (Stripe Connect) and verification (Checkr or similar) sit as adjacent supporting services rather than inside the engine, since they're already external, webhook-driven systems — this keeps a slow third-party API call off the critical accept/decline path.



\*\*Dispatch speed:\*\* the real lever for fast time-to-driver-acceptance is \*\*broadcast dispatch\*\* (offer to all qualifying drivers simultaneously, first-to-accept wins) rather than a sequential single-offer-with-timeout cascade — the latter is where seconds-to-minutes actually hide, far more than any matching-algorithm computation time. Match ranking itself is sub-millisecond at single-city scale regardless of implementation language; a custom low-level (C) rewrite of the ranking step is not warranted at this stage. If genuine low-level performance work is ever needed later, Uber's open-source H3 library (C core, with Python/JS/Go/Java bindings) already solves the geospatial matching problem, and Rust is the more maintainable choice over raw C for a solo maintainer.



\*\*Cost reality check:\*\* at single-city MVP scale, third-party per-call fees (background checks, maps, SMS), baseline compute, and delivery-proof-photo storage/bandwidth all dwarf the matching engine's own network traffic — its JSON messages are a rounding error. If byte-cost ever matters, compressing photos before upload is the real lever, not packet-optimizing dispatch messages. A compact binary format (Protocol Buffers/MessagePack) for engine messages is a reasonable, low-effort choice on its own merits, independent of the cost argument.



\## 6. Build and rollout plan



\*\*Phase 1 — Core loop.\*\* Standard tier only, closed beta, single city. Validates the riskiest assumption: does the rate-card matching mechanism actually achieve liquidity and produce clean matches in a real market.



\*\*Phase 2 — Add QoS tiers.\*\* Background checks and insurance verification layered in before public launch.



\*\*Phase 3 — Public launch.\*\* Full tiers, citywide.



\*\*Platform note:\*\* the initial web build is a proof of concept, not the end-state client — the plan is to move quickly to native iOS/Android apps (likely React Native or Flutter for a shared codebase, given solo development) once the mechanism is validated. Because the matching engine is architecturally isolated behind a stable command/event contract, this swap doesn't require touching the engine itself.



\*\*Go-to-market:\*\* the product serves the full city from launch, but early recruiting and marketing effort should concentrate in one dense sub-area (e.g. a downtown core or university district) rather than spreading thin — liquidity, not geography, is the actual constraint.



\*\*Compliance notes for the native build:\*\*

\- Real-world service/delivery apps are exempt from Apple's in-app purchase requirement (0% commission for physical goods and real-world services) — Stripe Connect can be used directly.

\- Apple Developer Program organizational enrollment requires a registered legal entity (D-U-N-S number) — the PBC needs to be formally incorporated before App Store submission, not after.



\## 7. Open items and next steps



\- \[ ] Engage corporate counsel to draft the PBC certificate of incorporation, including the specific public benefit statement

\- \[ ] Engage employment counsel on independent contractor classification, particularly for any future expansion into ABC-test states beyond California

\- \[ ] Finalize the fee-change notice mechanism: sequential vs. overlapping 60/90-day windows; carve-out (if any) for vendor cost pass-throughs

\- \[ ] Design the rate card schema (base fee + per-mile/time + size/weight tiers)

\- \[ ] Select background check vendor (Checkr or comparable) and define the insurance verification workflow (manual review likely at MVP scale)

\- \[ ] Build and test Phase 1 closed beta (Standard tier, core loop only)

\- \[ ] Decide React Native vs. Flutter for the native app build

\- \[ ] Sequence PBC incorporation ahead of Apple Developer Program enrollment

