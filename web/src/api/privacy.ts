import { downloadFile, request } from "./client";
import type { AuthenticatorSetUp, BackupCodes, SecurityActivity, SignedInDevice, TwoStepStatus } from "./privacy.types";

export const twoStep = {
  status: () => request<TwoStepStatus>("GET", "/api/account/two-step"),
  start: (password: string) => request<AuthenticatorSetUp>("POST", "/api/account/two-step/start", { password }),
  confirm: (code: string) => request<BackupCodes>("POST", "/api/account/two-step/confirm", { code }),
  turnOff: (password: string, code: string) => request<void>("POST", "/api/account/two-step/off", { password, code }),
  newBackupCodes: (password: string, code: string) => request<BackupCodes>("POST", "/api/account/two-step/backup-codes", { password, code }),
  finishSignIn: (signInToken: string, code: string) => request<void>("POST", "/api/account/sign-in/two-step", { sign_in_token: signInToken, code }),
};

export const privacy = {
  devices: () => request<SignedInDevice[]>("GET", "/api/account/devices"),
  signOutDevice: (deviceId: string) => request<void>("DELETE", `/api/account/devices/${deviceId}`),
  signOutOthers: () => request<void>("POST", "/api/account/sign-out-others"),
  securityActivity: () => request<SecurityActivity[]>("GET", "/api/account/security-activity"),
  downloadMyData: () => downloadFile("/api/account/my-data"),
};
