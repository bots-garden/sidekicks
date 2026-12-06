# Permissions: why "never" comes before "reject once"

An agent can run commands and change files in its sandbox. ACP lets it ask first: it describes the tool call (a kind such as `execute` or `edit`, a title such as `bash: ls`, its raw input, the files it touches) and offers options. Sidekicks turns that request into a card in the conversation of the agent that asks. This page explains the choices behind it; the decisions are ADR 0001 (fact list) and ADR 0008 (decisions 3 and 6), the exact behaviour is in the [events reference](../reference/events.md#permission-requests), and what the card shows in [the conversation reference](../reference/the-conversation.md#permission-cards).

## Options are read by kind, not by position

Every agent words and orders its options its own way (mm offers `allow`, `allow_always`, `reject`, `never`; Claude has its own labels). What does not change is the *kind* of each option: allow once, allow always, reject once, reject always. Sidekicks reads the kind, shows the options under its own labels in a fixed order, and keeps the agent's label as a hint. The same card then works with every agent.

## Small models do not take no for an answer

During the spikes of the Go version, a small local model refused once retried forty times. Refused "never in this session", it stopped asking. So:

- "never" (`reject_always`) is shown **before** "reject once", and a plain "Reject" chooses "never" when the agent offers it;
- Sidekicks counts the refusals an agent gets during a turn; after two, its next request carries a flag that tells the card to offer stopping the agent.

The count starts again at each turn: a refusal in an earlier conversation says nothing about this one.

## Stop always stops

ACP requires the client to answer the pending permission requests "cancelled" when it cancels a turn. Some agents wait for that answer before they end the turn: if the answer depended on the card, a Stop pressed while a card is open would never end the turn. So the ACP client answers "cancelled" itself, at the moment it sends `session/cancel`, whatever the interface does; the channel closes its cards at the same time. A request is answered once: a click that arrives after Stop is refused rather than sent to an agent that no longer waits.

## The request belongs to its conversation

The card appears under the answer the agent is writing, not in a dialog over the whole window: the other conversations go on, and the question stays next to what led to it. When the agent only names the tool call in its request, Sidekicks completes it with what the answer already shows of that call (its title and kind).
