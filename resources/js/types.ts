type DateTime = string;

export type Nullable<T> = T | null;

export interface User {
  id: number;
  name: string;
  email: string;
  /* @chisel-2fa */
  two_factor_enabled: boolean;
  /* @end-chisel-2fa */
  email_verified_at: Nullable<DateTime>;
  created_at: DateTime;
  updated_at: DateTime;
}

export interface Auth {
  user: Nullable<User & {}>;
}

export type InertiaSharedProps<T = {}> = T & {
  jetstream: {
    /* @chisel-2fa */
    canManageTwoFactorAuthentication: boolean;
    /* @end-chisel-2fa */
    canUpdatePassword: boolean;
    canUpdateProfileInformation: boolean;
    flash: any;
    /* @chisel-account-deletion */
    hasAccountDeletionFeatures: boolean;
    /* @end-chisel-account-deletion */
    managesProfilePhotos: boolean;
    /* @chisel-email-verification */
    hasEmailVerification: boolean;
    /* @end-chisel-email-verification */
  };
  auth: Auth;
  errorBags: any;
  errors: any;
};

export interface Session {
  id: number;
  ip_address: string;
  is_current_device: boolean;
  agent: {
    is_desktop: boolean;
    platform: string;
    browser: string;
  };
  last_active: DateTime;
}
