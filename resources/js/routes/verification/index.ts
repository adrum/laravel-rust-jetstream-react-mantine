import { route, routeWithParams } from '@/lib/route';

export const notice = route('get', '/email/verify');
export const verify = routeWithParams('get', '/email/verify/{id}/{hash}');
export const send = route('post', '/email/verification-notification');
