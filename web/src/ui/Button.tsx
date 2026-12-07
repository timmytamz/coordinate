import type { ButtonHTMLAttributes } from "react";

interface ButtonProps extends ButtonHTMLAttributes<HTMLButtonElement> {
  isStrong?: boolean;
  isPill?: boolean;
  isDanger?: boolean;
}

export function Button({ isStrong = false, isPill = false, isDanger = false, className = "", type = "button", ...rest }: ButtonProps) {
  const classes = ["button", isStrong ? "button-strong" : "", isPill ? "button-pill" : "", isDanger ? "button-danger" : "", className].filter(Boolean).join(" ");
  return <button type={type} className={classes} {...rest} />;
}
