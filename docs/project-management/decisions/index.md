# Current approved policies

These documents describe approved requirements. Code and tests establish implementation and verification; a policy is not itself evidence of a passing build. Where older detail conflicts with a current explicit user decision, the current decision governs.

| Area | Owner |
| --- | --- |
| Product and interface | [Current product policy](current-product-policy.md), [Web and UI decision index](web-and-ui.md), [shell and styling](web-shell.md), [Practice interface](practice-ui.md), [speech and services](audio-and-services.md), [Browse and Courses](browse-and-courses.md) |
| AI Tutor (approved future feature) | [Product decisions AT-01–18](../../learning-practice/ai-tutor/product-specification.md); implementation deferred |
| Domain and learning foundation | [Foundations](foundations.md) |
| Deterministic generation | [Rounds and replay](rounds-and-replay.md) |
| Dictionary and source authority | [Database and artifacts](database-and-artifacts.md) |
| Plugin dependency and UI ownership | [Feature plugin policies](plugin-policy.md) |
| Language-agnostic presentation | [Declarative presentation policy](presentation-policy.md) |
| Engineering and infrastructure | [Process and infrastructure](process-and-infra.md) |

During development, no backward compatibility is required. Dependency changes require explicit approval. Preserve source licensing, user data boundaries and deterministic behavior. Agent rules live in root `AGENTS.md`. Track implementation and acceptance tasks in [Current state](../current.md).
