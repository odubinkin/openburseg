# Multiplayer orders and audio parity plan

Apply the campaign player rules to every participating house. Keep campaign AI, saves, audio ordering and random draws intact. Use existing commands and transient cues. No extracted resources belong in fixtures or documentation.

| Step | Shared behavior | Acceptance |
| --- | --- | --- |
| 1 | Hit reaction | Manual units skip campaign AI retaliation even in the second slot. |
| 2 | Failed route | A blocked manual attack clears the target and takes the campaign area guard path. Preserve transport exceptions. |
| 3 | Projectile launch | Use the same manual owner check as unit creation. Test with distinct synthetic AI and player orders. |
| 4 | Base attack | Warn the owner again after the campaign cooldown. No warning for bystanders. |
| 5 | Building loss | Use the owner's faction announcement and the enemy announcement for witnesses only. |
| 6 | Hostile contact | Track newly visible hostile units per house, use the campaign cooldown and suppress repeats for continuous contact. |
| 7 | Delivery | Route carryall unloading and refinery exit cues to the receiving house. |

Run synthetic checks with each player in both slots, exercise hidden and repeated events, and run the offline campaign and graphical suites plus desktop and WebAssembly checks. Review all staged text for asset hygiene. Upgrade rules together on all endpoints because orders affect simulation and replay. The wire schema stays unchanged.
