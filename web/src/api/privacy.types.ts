export interface TwoStepStatus {
  is_on: boolean;
  backup_codes_left: number;
}

export interface AuthenticatorSetUp {
  key: string;
  address: string;
  picture: boolean[][];
}

export interface BackupCodes {
  backup_codes: string[];
}

export interface SignedInDevice {
  id: string;
  name: string;
  last_used_at: string;
  is_this_device: boolean;
}

export type SecurityEvent =
  | "signed_up"
  | "signed_in"
  | "wrong_password"
  | "wrong_two_step_code"
  | "backup_code_used"
  | "two_step_on"
  | "two_step_off"
  | "backup_codes_renewed"
  | "password_changed"
  | "password_reset"
  | "device_signed_out"
  | "signed_out_other_devices"
  | "signed_out_everywhere";

export interface SecurityActivity {
  what: SecurityEvent;
  device: string;
  at: string;
}

export interface SignInReply {
  two_step_needed?: boolean;
  sign_in_token?: string;
}
