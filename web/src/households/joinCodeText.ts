const JOIN_CODE = /^[A-HJ-NP-Z2-9]{12}$/;
const GROUP_OF_FOUR = /.{4}/g;

export function joinCodeInGroups(typed: string): string | null {
  const characters = typed.replace(/[\s-]/g, "").toUpperCase();
  if (!JOIN_CODE.test(characters)) return null;
  return (characters.match(GROUP_OF_FOUR) ?? []).join("-");
}
