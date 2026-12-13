import { Link, useForm, Head } from '@inertiajs/react';
import classNames from 'classnames';
import React from 'react';
import AuthenticationCard from '@/Components/AuthenticationCard';
import { TextInput, Button } from '@mantine/core';
import { login } from '@/routes';
import { store } from '@/routes/register';

type FormProps = {
  name: string;
  email: string;
  password: string;
  password_confirmation: string;
};

export default function Register() {
  const form = useForm<FormProps>({
    name: '',
    email: '',
    password: '',
    password_confirmation: '',
  });

  function onSubmit(e: React.FormEvent) {
    e.preventDefault();
    form.submit(store(), {
      onFinish: () => form.reset('password', 'password_confirmation'),
    });
  }

  return (
    <AuthenticationCard>
      <Head title="Register" />

      <form onSubmit={onSubmit}>
        <div>
          <TextInput
            id="name"
            type="text"
            label="Name"
            error={form.errors.name}
            className="mt-1 block w-full"
            value={form.data.name}
            onChange={(e) => form.setData('name', e.currentTarget.value)}
            required
            autoFocus
            autoComplete="name"
          />
        </div>

        <div className="mt-4">
          <TextInput
            id="email"
            type="email"
            label="Email"
            error={form.errors.email}
            className="mt-1 block w-full"
            value={form.data.email}
            onChange={(e) => form.setData('email', e.currentTarget.value)}
            required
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
            autoComplete="new-password"
          />
        </div>

        <div className="mt-4">
          <TextInput
            id="password_confirmation"
            type="password"
            label="Confirm Password"
            error={form.errors.password_confirmation}
            className="mt-1 block w-full"
            value={form.data.password_confirmation}
            onChange={(e) =>
              form.setData('password_confirmation', e.currentTarget.value)
            }
            required
            autoComplete="new-password"
          />
        </div>

        <div className="mt-4 flex items-center justify-end">
          <Link
            href={login()}
            className="rounded-md text-sm text-gray-600 underline hover:text-gray-900 focus:ring-2 focus:ring-indigo-500 focus:ring-offset-2 focus:outline-hidden dark:text-gray-400 dark:hover:text-gray-100 dark:focus:ring-offset-gray-800"
          >
            Already registered?
          </Link>

          <Button
            type="submit"
            className={classNames('ml-4', { 'opacity-25': form.processing })}
            disabled={form.processing}
          >
            Register
          </Button>
        </div>
      </form>
    </AuthenticationCard>
  );
}
