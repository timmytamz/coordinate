const PHOTO_STEPS = [
  "Take a photo in your AI app: your fridge, freezer or a pantry shelf. One shelf per photo is best.",
  "Send it with this line: Add everything in this photo to Coordinate’s fridge",
  "Check Inventory. Something wrong? Tap Undo on that change.",
];

export function PhotosBody() {
  return (
    <>
      <ol className="invite-steps" aria-label="Steps">
        {PHOTO_STEPS.map((step) => <li key={step}>{step}</li>)}
      </ol>
      <section className="panel panel-plain tour-panel">
        <h2 className="panel-title">No AI?</h2>
        <p>On Inventory, tap Add and type what you see.</p>
      </section>
      <section className="panel panel-cream tour-panel">
        <h2 className="panel-title">Help is always here</h2>
        <p>Tap your picture at the top, then Help. On a computer, Help is in the side menu.</p>
      </section>
    </>
  );
}
