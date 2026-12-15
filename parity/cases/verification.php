<?php

// VerifiesEmails with the sidebar VerificationController.

require_once dirname(__DIR__) . '/lib.php';

use Illuminate\Auth\Notifications\VerifyEmail;
use Illuminate\Support\Facades\Notification;
use Illuminate\Support\Facades\URL;

return function ($app) {
    parity_boot($app);
    $unverified = parity_user('new@example.com', 'the password', ['email_verified_at' => null]);
    parity_user('old@example.com', 'the password', ['email_verified_at' => now()]);
    $other = parity_user('other@example.com', 'the password', ['email_verified_at' => null]);
    Notification::fake();

    $signed = fn ($user, $hash = null) => parse_url(URL::temporarySignedRoute('verification.verify', now()->addMinutes(60), ['id' => $user->id, 'hash' => $hash ?? sha1($user->email)]), PHP_URL_PATH)
        . '?' . parse_url(URL::temporarySignedRoute('verification.verify', now()->addMinutes(60), ['id' => $user->id, 'hash' => $hash ?? sha1($user->email)]), PHP_URL_QUERY);

    $login = function (string $email) use ($app) {
        $browser = new ParityBrowser($app);
        $browser->request('POST', '/login', ['email' => $email, 'password' => 'the password']);

        return $browser;
    };

    $out = ['guest_notice' => (new ParityBrowser($app))->request('GET', '/email/verify')];

    $new = $login('new@example.com');
    $out['notice'] = $new->screen('/email/verify');
    $out['verified_user_notice'] = $login('old@example.com')->request('GET', '/email/verify');

    $new->request('POST', '/email/resend', [], referer: '/email/verify');
    $out['resend_screen'] = $new->screen('/email/verify');
    $out['resend_mail'] = Notification::sent($unverified, VerifyEmail::class)->count();
    $out['resend_json'] = $new->request('POST', '/email/resend', [], json: true)['status'];
    $out['resend_verified'] = $login('old@example.com')->request('POST', '/email/resend', []);
    $out['resend_verified_json'] = $login('old@example.com')->request('POST', '/email/resend', [], json: true)['status'];

    $out['verify_unsigned'] = $new->request('GET', '/email/verify/' . $unverified->id . '/' . sha1($unverified->email))['status'];
    $out['verify_other_id'] = $login('new@example.com')->request('GET', $signed($other))['status'];
    $out['verify_wrong_hash'] = $login('new@example.com')->request('GET', $signed($unverified, sha1('x@example.com')))['status'];
    $out['verify_guest'] = (new ParityBrowser($app))->request('GET', $signed($unverified));

    $json = $login('new@example.com');
    $out['verify_json'] = $json->request('GET', $signed($unverified), json: true);
    $out['verified_after_json'] = $unverified->fresh()->email_verified_at !== null;
    $unverified->forceFill(['email_verified_at' => null])->save();

    $app['cache']->flush(); // the route is throttled to 6 a minute; the earlier requests used them
    $out['verify_success'] = $login('new@example.com')->request('GET', $signed($unverified));
    $out['verified_after'] = $unverified->fresh()->email_verified_at !== null;
    $out['verify_again'] = $login('new@example.com')->request('GET', $signed($unverified));

    return $out;
};
