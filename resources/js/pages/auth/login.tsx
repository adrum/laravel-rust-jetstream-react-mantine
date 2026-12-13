import { Link, useForm, Head } from '@inertiajs/react';
import classNames from 'classnames';
import React from 'react';
import AuthenticationCard from '@/Components/AuthenticationCard';
/* @chisel-passkeys */
import PasskeyVerify from '@/Components/PasskeyVerify';
/* @end-chisel-passkeys */
import { Button, Checkbox, TextInput } from '@mantine/core';
/* @chisel-registration */
import { register } from '@/routes';
/* @end-chisel-registration */
import { store } from '@/routes/login';
import { request } from '@/routes/password';

interface Props {
  canResetPassword: boolean;
  status: string;
}

export default function Login({ canResetPassword, status }: Props) {
  const form = useForm({
    email: '',
    password: '',
    remember: '',
  });

  function onSubmit(e: React.FormEvent) {
    e.preventDefault();
    form.submit(store(), {
      onFinish: () => form.reset('password'),
    });
  }

  return (
    <AuthenticationCard>
      <Head title="Login" />

      {status && (
        <div className="mb-4 text-sm font-medium text-green-600 dark:text-green-400">
          {status}
        </div>
      )}

      {/* @chisel-passkeys */}
      <PasskeyVerify />
      {/* @end-chisel-passkeys */}

      <form onSubmit={onSubmit}>
        <div>
          <TextInput
            id="email"
            type="email"
            label="Email"
            error={form.errors.email}
            className="mt-1 block w-full"
            value={form.data.email}
            onChange={(e) => form.setData('email', e.currentTarget.value)}
            required
            autoFocus
          />
        </div>

        <div className="mt-4">
          <TextInput
            id="password"
            type="password"
            label="Password"
            error={form.errors.password}
            className="mt-1 block w-full"
            value={form.data.password}
            onChange={(e) => form.setData('password', e.currentTarget.value)}
            required
            autoComplete="current-password"
          />
        </div>

        <div className="mt-4">
          <label className="flex items-center">
            <Checkbox
              name="remember"
              label="Remember me"
              checked={form.data.remember === 'on'}
              onChange={(e) =>
                form.setData('remember', e.currentTarget.checked ? 'on' : '')
              }
            />
          </label>
        </div>

        <div className="mt-4 flex flex-col space-y-2 md:flex-row md:items-center md:justify-between md:space-y-0">
          {canResetPassword && (
            <div>
              <Link
                href={request()}
                className="rounded-md text-sm text-gray-600 underline hover:text-gray-900 focus:ring-2 focus:ring-indigo-500 focus:ring-offset-2 focus:outline-hidden dark:text-gray-400 dark:hover:text-gray-100 dark:focus:ring-offset-gray-800"
              >
                Forgot your password?
              </Link>
            </div>
          )}

          <div className="flex items-center justify-end">
            {/* @chisel-registration */}
            <Link
              href={register()}
              className="rounded-md text-sm text-gray-600 underline hover:text-gray-900 focus:ring-2 focus:ring-indigo-500 focus:ring-offset-2 focus:outline-hidden dark:text-gray-400 dark:hover:text-gray-100 dark:focus:ring-offset-gray-800"
            >
              Need an account?
            </Link>
            {/* @end-chisel-registration */}

            <Button
              type="submit"
              className={classNames('ml-4', { 'opacity-25': form.processing })}
              disabled={form.processing}
            >
              Log in
            </Button>
          </div>
        </div>
      </form>
    </AuthenticationCard>
  );
}
