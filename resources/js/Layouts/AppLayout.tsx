import { router } from '@inertiajs/core';
import { Link, Head } from '@inertiajs/react';
import classNames from 'classnames';
import React, { PropsWithChildren, useState } from 'react';
import { useCurrentUrl } from '@/Hooks/useCurrentUrl';
import useTypedPage from '@/Hooks/useTypedPage';
import ApplicationMark from '@/Components/ApplicationMark';
import Banner from '@/Components/Banner';
import NavLink from '@/Components/NavLink';
import ResponsiveNavLink from '@/Components/ResponsiveNavLink';
import { Button, Menu } from '@mantine/core';
import { useAppearance } from '@/Hooks/useAppearance';
import { dashboard, logout as logoutRoute } from '@/routes';
import { show as profileShow } from '@/routes/profile';

interface Props {
  title: string;
  renderHeader?: () => React.JSX.Element;
}

export default function AppLayout({
  title,
  renderHeader,
  children,
}: PropsWithChildren<Props>) {
  const page = useTypedPage();
  const { isCurrentUrl } = useCurrentUrl();
  useAppearance();
  const [showingNavigationDropdown, setShowingNavigationDropdown] =
    useState(false);

  function logout(e: React.FormEvent) {
    e.preventDefault();
    router.post(logoutRoute.url());
  }

  return (
    <div>
      <Head title={title} />

      <Banner />

      <div className="min-h-screen bg-gray-100 dark:bg-gray-900">
        <nav className="border-b border-gray-100 bg-white dark:border-gray-700 dark:bg-gray-800">
          {/* <!-- Primary Navigation Menu --> */}
          <div className="mx-auto max-w-7xl px-4 sm:px-6 lg:px-8">
            <div className="flex h-16 justify-between">
              <div className="flex">
                {/* <!-- Logo --> */}
                <div className="flex shrink-0 items-center">
                  <Link href={dashboard()}>
                    <ApplicationMark className="block h-9 w-auto" />
                  </Link>
                </div>

                {/* <!-- Navigation Links --> */}
                <div className="hidden space-x-8 sm:-my-px sm:ml-10 sm:flex">
                  <NavLink
                    href={dashboard()}
                    active={isCurrentUrl(dashboard())}
                  >
                    Dashboard
                  </NavLink>
                </div>
              </div>

              <div className="hidden sm:ml-6 sm:flex sm:items-center">
                {/* <!-- Settings Dropdown --> */}
                <div className="relative ml-3">
                  <Menu position="bottom-end" shadow="md" width="160">
                    <Menu.Target>
                      <Button
                        variant="subtle"
                        className="p-0 hover:bg-transparent"
                        size="sm"
                        radius="xl"
                      >
                        {!page.props.jetstream.managesProfilePhotos ? (
                          <span className="inline-flex rounded-md">
                            {page.props.auth.user?.name}

                            <svg
                              className="-mr-0.5 ml-2 h-4 w-4"
                              xmlns="http://www.w3.org/2000/svg"
                              viewBox="0 0 20 20"
                              fill="currentColor"
                            >
                              <path
                                strokeLinecap="round"
                                strokeLinejoin="round"
                                d="M19.5 8.25l-7.5 7.5-7.5-7.5"
                              />
                            </svg>
                          </span>
                        ) : null}
                      </Button>
                    </Menu.Target>

                    <Menu.Dropdown>
                      {/* <!-- Account Management --> */}
                      <Menu.Label>Manage Account</Menu.Label>

                      <Menu.Item component={Link} href={profileShow()}>
                        Profile
                      </Menu.Item>

                      <Menu.Divider />

                      {/* <!-- Authentication --> */}
                      <form onSubmit={logout}>
                        <Menu.Item type="submit">Log Out</Menu.Item>
                      </form>
                    </Menu.Dropdown>
                  </Menu>
                </div>
              </div>

              {/* <!-- Hamburger --> */}
              <div className="-mr-2 flex items-center sm:hidden">
                <Button
                  variant="subtle"
                  color="gray"
                  onClick={() =>
                    setShowingNavigationDropdown(!showingNavigationDropdown)
                  }
                >
                  <div className="inline-flex items-center justify-center rounded-md transition duration-150 ease-in-out">
                    <svg
                      className="h-6 w-6"
                      stroke="currentColor"
                      fill="none"
                      viewBox="0 0 24 24"
                    >
                      <path
                        className={classNames({
                          hidden: showingNavigationDropdown,
                          'inline-flex': !showingNavigationDropdown,
                        })}
                        strokeLinecap="round"
                        strokeLinejoin="round"
                        strokeWidth="2"
                        d="M4 6h16M4 12h16M4 18h16"
                      />
                      <path
                        className={classNames({
                          hidden: !showingNavigationDropdown,
                          'inline-flex': showingNavigationDropdown,
                        })}
                        strokeLinecap="round"
                        strokeLinejoin="round"
                        strokeWidth="2"
                        d="M6 18L18 6M6 6l12 12"
                      />
                    </svg>
                  </div>
                </Button>
              </div>
            </div>
          </div>

          {/* <!-- Responsive Navigation Menu --> */}
          <div
            className={classNames('sm:hidden', {
              block: showingNavigationDropdown,
              hidden: !showingNavigationDropdown,
            })}
          >
            <div className="space-y-1 pt-2 pb-3">
              <ResponsiveNavLink
                href={dashboard()}
                active={isCurrentUrl(dashboard())}
              >
                Dashboard
              </ResponsiveNavLink>
            </div>

            {/* <!-- Responsive Settings Options --> */}
            <div className="border-t border-gray-200 pt-4 pb-1 dark:border-gray-600">
              <div className="flex items-center px-4">
                <div>
                  <div className="text-base font-medium text-gray-800 dark:text-gray-200">
                    {page.props.auth.user?.name}
                  </div>
                  <div className="text-sm font-medium text-gray-500">
                    {page.props.auth.user?.email}
                  </div>
                </div>
              </div>

              <div className="mt-3 space-y-1">
                <ResponsiveNavLink
                  href={profileShow()}
                  active={isCurrentUrl(profileShow())}
                >
                  Profile
                </ResponsiveNavLink>

                {/* <!-- Authentication --> */}
                <form method="POST" onSubmit={logout}>
                  <ResponsiveNavLink as="button">Log Out</ResponsiveNavLink>
                </form>
              </div>
            </div>
          </div>
        </nav>

        {/* <!-- Page Heading --> */}
        {renderHeader ? (
          <header className="bg-white shadow-sm dark:bg-gray-800">
            <div className="mx-auto max-w-7xl px-4 py-6 sm:px-6 lg:px-8">
              {renderHeader()}
            </div>
          </header>
        ) : null}

        {/* <!-- Page Content --> */}
        <main>{children}</main>
      </div>
    </div>
  );
}
