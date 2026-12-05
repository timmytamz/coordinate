import type { SecurityEvent } from "../api/privacy.types";

const EVENT_WORDS: Record<SecurityEvent, string> = {
  signed_up: "Account made",
  signed_in: "Signed in",
  wrong_password: "Wrong password typed",
  wrong_two_step_code: "Wrong code typed",
  backup_code_used: "Backup code used",
  two_step_on: "Two-step sign-in turned on",
  two_step_off: "Two-step sign-in turned off",
  backup_codes_renewed: "New backup codes made",
  password_changed: "Password changed",
  password_reset: "Password reset with the recovery code",
  device_signed_out: "A device was signed out",
  signed_out_other_devices: "Signed out everywhere else",
  signed_out_everywhere: "Signed out everywhere",
};

const WORTH_A_LOOK: SecurityEvent[] = ["wrong_password", "wrong_two_step_code", "two_step_off", "password_reset"];
const FEW_BACKUP_CODES = 2;
const WHEN: Intl.DateTimeFormatOptions = { day: "numeric", month: "short", hour: "numeric", minute: "2-digit" };

export function eventWords(event: SecurityEvent): string {
  return EVENT_WORDS[event];
}

export function isWorthALook(event: SecurityEvent): boolean {
  return WORTH_A_LOOK.includes(event);
}

export function whenText(storedTime: string): string {
  return new Date(storedTime.replace(" ", "T")).toLocaleString("en-AU", WHEN);
}

export function backupCodesText(left: number): string {
  if (left <= FEW_BACKUP_CODES) return `Only ${left} left. Get new ones soon.`;
  return `${left} of 10 left · each works once`;
}

export function groupedKey(key: string): string {
  return key.match(/.{1,4}/g)?.join(" ") ?? key;
}
