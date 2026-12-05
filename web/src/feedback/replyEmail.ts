const LONGEST_EMAIL = 254;
export const REPLY_EMAIL_PROBLEM = "That email doesn’t look right. Fix it, or leave the box empty.";

function looksLikeAnEmail(email: string): boolean {
  const [person, domain, ...rest] = email.split("@");
  return email.length <= LONGEST_EMAIL && rest.length === 0 && Boolean(person) && Boolean(domain?.includes("."));
}

export function replyEmailProblem(typed: string): string | null {
  const email = typed.trim();
  if (!email) return null;
  return looksLikeAnEmail(email) ? null : REPLY_EMAIL_PROBLEM;
}
