import { route, routeWithParams } from '@/lib/route';

export const create = route('get', '/teams/create');
export const store = route('post', '/teams');
export const show = routeWithParams('get', '/teams/{team}');
export const update = routeWithParams('put', '/teams/{team}');
export const destroy = routeWithParams('delete', '/teams/{team}');
