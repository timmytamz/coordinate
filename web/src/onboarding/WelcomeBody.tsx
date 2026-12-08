export function WelcomeBody() {
  return (
    <>
      <section className="panel panel-plain tour-panel">
        <h2 className="panel-title">Everyone sees the same lists</h2>
        <p>Tick off a chore or use the last egg, and the others see it straight away.</p>
      </section>
      <section className="panel panel-blue tour-panel">
        <h2 className="panel-title">Easiest of all: just ask your AI</h2>
        <p>If you use Claude, Grok or ChatGPT, it can do the typing for you. Talk to it like a person:</p>
        <p className="help-saying">“We’re out of milk, add it to the shopping.”</p>
      </section>
      <p className="muted">Short steps. Skip any of them and find them again in Help.</p>
    </>
  );
}
