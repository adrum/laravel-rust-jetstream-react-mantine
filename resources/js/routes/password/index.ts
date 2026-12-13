import { route, routeWithParams } from '@/lib/route';

export const request = route('get', '/forgot-password');
export const reset = routeWithParams('get', '/reset-password/{token}');
export const email = route('post', '/forgot-password');
export const update = route('post', '/reset-password');
export const confirm = route('get', '/user/confirm-password');
export const confirmation = route('get', '/user/confirmed-password-status');
