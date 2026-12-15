<?php

// SendsPasswordResetEmails and ResetsPasswords with the sidebar controllers.

require_once dirname(__DIR__) . '/lib.php';

use Illuminate\Auth\Notifications\ResetPassword;
use Illuminate\Support\Facades\Hash;
use Illuminate\Support\Facades\Notification;

return function ($app) {
    parity_boot($app);
    $user = parity_user('ana@example.com', 'old password 1');
    $out = ['forgot_screen' => (new ParityBrowser($app))->screen('/password/reset')];

    Notification::fake();

    $out['forgot_invalid_email'] = (new ParityBrowser($app))->request('POST', '/password/email', ['email' => 'nope'], json: true);
    $out['forgot_empty'] = (new ParityBrowser($app))->request('POST', '/password/email', [], json: true);

    // PHP tells whether the address exists; the framework's `Passwords` never does (see docs/parity.md).
    $unknown = new ParityBrowser($app);
    $unknown->request('POST', '/password/email', ['email' => 'nobody@example.com'], referer: '/password/reset');
    $out['forgot_unknown'] = $unknown->screen('/password/reset');
    $out['forgot_unknown_json'] = (new ParityBrowser($app))->request('POST', '/password/email', ['email' => 'nobody@example.com'], json: true);

    $known = new ParityBrowser($app);
    $known->request('POST', '/password/email', ['email' => 'ana@example.com'], referer: '/password/reset');
    $out['forgot_known'] = $known->screen('/password/reset');
    $out['mail_sent'] = Notification::sent($user, ResetPassword::class)->count();
    $token = Notification::sent($user, ResetPassword::class)->first()->token;

    $out['reset_screen'] = (new ParityBrowser($app))->screen('/password/reset/' . $token . '?email=ana%40example.com');

    $reset = fn (array $data, bool $json = true) => (new ParityBrowser($app))->request('POST', '/password/reset', $data, json: $json, referer: '/password/reset/' . $token);
    $good = ['token' => $token, 'email' => 'ana@example.com', 'password' => 'brand new pass', 'password_confirmation' => 'brand new pass'];

    $out['reset_empty'] = $reset([]);
    $out['reset_short'] = $reset(['password' => 'short', 'password_confirmation' => 'short'] + $good);
    $out['reset_not_confirmed'] = $reset(['password_confirmation' => 'different'] + $good);
    $out['reset_bad_token'] = $reset(['token' => 'wrong'] + $good);
    $out['reset_unknown_user'] = $reset(['email' => 'nobody@example.com'] + $good);

    $web = new ParityBrowser($app);
    $web->request('POST', '/password/reset', ['token' => 'wrong'] + $good, referer: '/password/reset/' . $token . '?email=ana%40example.com');
    $out['reset_failure_screen'] = $web->screen('/password/reset/wrong?email=ana%40example.com');

    $before = $user->fresh()->remember_token;
    $ok = new ParityBrowser($app);
    $out['reset_success'] = $ok->request('POST', '/password/reset', $good, referer: '/password/reset/' . $token);
    $out['reset_success_home'] = $ok->request('GET', '/home')['status'];
    $after = $user->fresh();
    $out['reset_stored'] = [
        'new_password_ok' => Hash::check('brand new pass', $after->password),
        'old_password_ok' => Hash::check('old password 1', $after->password),
        'hash_prefix'     => substr($after->password, 0, 4),
        'remember_token_rotated' => $after->remember_token !== $before,
    ];
    // A token works once.
    $out['reset_token_reused'] = $reset(['password' => 'another new pw', 'password_confirmation' => 'another new pw'] + $good);

    return $out;
};
