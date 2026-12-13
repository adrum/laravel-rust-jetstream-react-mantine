import { route, routeWithParams } from '@/lib/route';

export const index = route('get', '/user/api-tokens');
export const store = route('post', '/user/api-tokens');
export const update = routeWithParams('put', '/user/api-tokens/{token}');
export const destroy = routeWithParams('delete', '/user/api-tokens/{token}');
