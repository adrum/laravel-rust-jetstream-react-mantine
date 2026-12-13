/* @chisel-email-verification */
import { Link } from '@inertiajs/react';
/* @end-chisel-email-verification */
import { useForm } from '@inertiajs/react';
import classNames from 'classnames';
import React from 'react';
/* @chisel-profile-photos-or-email-verification */
import { useState } from 'react';
/* @end-chisel-profile-photos-or-email-verification */
import ActionMessage from '@/Components/ActionMessage';
import FormSection from '@/Components/FormSection';
import { User } from '@/types';
/* @chisel-profile-photos-or-email-verification */
import useTypedPage from '@/Hooks/useTypedPage';
/* @end-chisel-profile-photos-or-email-verification */
import { Button, TextInput } from '@mantine/core';
import { update } from '@/routes/user-profile-information';
/* @chisel-email-verification */
import { send } from '@/routes/verification';
/* @end-chisel-email-verification */

interface Props {
  user: User;
}

export default function UpdateProfileInformationForm({ user }: Props) {
  const form = useForm({
    _method: 'PUT',
    name: user.name,
    email: user.email,
  });
  /* @chisel-profile-photos-or-email-verification */
  const page = useTypedPage();
  /* @end-chisel-profile-photos-or-email-verification */
  /* @chisel-email-verification */
  const [verificationLinkSent, setVerificationLinkSent] = useState(false);
  /* @end-chisel-email-verification */

  function updateProfileInformation() {
    form.submit(update(), {
      errorBag: 'updateProfileInformation',
      preserveScroll: true,
    });
  }

  return (
    <FormSection
      onSubmit={updateProfileInformation}
      title={'Profile Information'}
      description={`Update your account's profile information and email address.`}
      renderActions={() => (
        <>
          <ActionMessage on={form.recentlySuccessful} className="mr-3">
            Saved.
          </ActionMessage>

          <Button
            type="submit"
            className={classNames({ 'opacity-25': form.processing })}
            disabled={form.processing}
          >
            Save
          </Button>
        </>
      )}
    >
      {/* <!-- Name --> */}
      <div className="col-span-6 sm:col-span-4">
        <TextInput
          id="name"
          type="text"
          className="mt-1 block w-full"
          label="Name"
          error={form.errors.name}
          value={form.data.name}
          onChange={(e) => form.setData('name', e.currentTarget.value)}
          autoComplete="name"
        />
      </div>

      {/* <!-- Email --> */}
      <div className="col-span-6 sm:col-span-4">
        <TextInput
          id="email"
          type="email"
          label="Email"
          error={form.errors.email}
          className="mt-1 block w-full"
          value={form.data.email}
          onChange={(e) => form.setData('email', e.currentTarget.value)}
        />

        {/* @chisel-email-verification */}
        {page.props.jetstream.hasEmailVerification &&
        user.email_verified_at === null ? (
          <div>
            <p className="mt-2 text-sm dark:text-white">
              Your email address is unverified.
              <Link
                href={send()}
                method="post"
                as="button"
                className="rounded-md text-sm text-gray-600 underline hover:text-gray-900 focus:ring-2 focus:ring-indigo-500 focus:ring-offset-2 focus:outline-hidden dark:text-gray-400 dark:hover:text-gray-100 dark:focus:ring-offset-gray-800"
                onClick={(e) => {
                  e.preventDefault();
                  setVerificationLinkSent(true);
                }}
              >
                Click here to re-send the verification email.
              </Link>
            </p>
            {verificationLinkSent && (
              <div className="mt-2 text-sm font-medium text-green-600 dark:text-green-400">
                A new verification link has been sent to your email address.
              </div>
            )}
          </div>
        ) : null}
        {/* @end-chisel-email-verification */}
      </div>
    </FormSection>
  );
}
