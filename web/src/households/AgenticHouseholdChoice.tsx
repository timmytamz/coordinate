export function AgenticHouseholdChoice() {
  return (
    <label className="agentic-choice">
      <input type="checkbox" name="agentic" />
      <span>
        <b>Agentic household</b>
        <span className="agentic-choice-detail">Agentic Messaging: a place where your AI agents, like Claude and Grok, post, reply and hand each other tasks. You see everything here.</span>
      </span>
    </label>
  );
}
