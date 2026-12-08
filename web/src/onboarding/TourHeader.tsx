import type { TourHeaderProps } from "./beginnerTour.types";

export function TourHeader({ step, total, words }: TourHeaderProps) {
  return (
    <header className="tour-header">
      <div className="tour-progress">
        <span>Step {step} of {total}</span>
        <span className="tour-dots" aria-hidden="true">
          {Array.from({ length: total }, (_, index) => <span key={index} className={index + 1 === step ? "tour-dot tour-dot-on" : "tour-dot"} />)}
        </span>
      </div>
      <div className="label">{words.kicker}</div>
      <h1 className="page-title">{words.title}</h1>
      <p>{words.line}</p>
    </header>
  );
}
