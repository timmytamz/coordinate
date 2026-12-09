import type { SignInOptionProps } from "./extension.types";
import { useExtensions } from "./extensionsContext";

export function ExtraSignInOptions(props: SignInOptionProps) {
  const options = useExtensions().signInOptions ?? [];
  if (options.length === 0) return null;
  return (
    <div className="sign-in-options">
      {options.map((Option, index) => <Option key={index} {...props} />)}
      <p className="or-divider">or</p>
    </div>
  );
}
