import type { ProblemKind, ProblemListener } from "./problems.types";

const listeners = new Set<ProblemListener>();

export class ApiProblem extends Error {
  constructor(
    public readonly kind: ProblemKind,
    message: string,
    public readonly code: string | null = null,
  ) {
    super(message);
  }
}

export function reportProblem(problem: ApiProblem): void {
  listeners.forEach((listener) => listener(problem));
}

export function onProblem(listener: ProblemListener): () => void {
  listeners.add(listener);
  return () => listeners.delete(listener);
}
