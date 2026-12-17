<?php

// RegistersUsers with the RegisterController of the sidebar preset.

require_once dirname(__DIR__) . '/lib.php';

use Illuminate\Support\Facades\Hash;

return function ($app) {
    parity_boot($app);
    parity_user('taken@example.com', 'whatever');

    $out = [];
    $browser = new ParityBrowser($app);
    $out['screen'] = $browser->screen('/register');

    $try = function (array $data) use ($app) {
        return (new ParityBrowser($app))->request('POST', '/register', $data, json: true);
    };
    $good = ['name' => 'New User', 'email' => 'new@example.com', 'password' => 'long enough pw', 'password_confirmation' => 'long enough pw'];

    $out['empty'] = $try([]);
    $out['bad_email'] = $try(['email' => 'not-an-email'] + $good);
    $out['taken_email'] = $try(['email' => 'taken@example.com'] + $good);
    $out['short_password'] = $try(['password' => 'short', 'password_confirmation' => 'short'] + $good);
    $out['password_not_confirmed'] = $try(['password_confirmation' => 'different'] + $good);
    $out['long_name'] = $try(['name' => str_repeat('x', 256)] + $good);

    // The web flow: validation errors come back to the screen with the old input (never the password).
    $web = new ParityBrowser($app);
    $web->request('POST', '/register', ['email' => 'bad'] + $good, referer: '/register');
    $out['web_failure'] = $web->screen('/register');

    $ok = new ParityBrowser($app);
    $out['success'] = $ok->request('POST', '/register', $good, referer: '/register');
    $out['success_home'] = $ok->request('GET', '/home')['status'];
    $created = ParityUser::where('email', 'new@example.com')->first();
    $out['created'] = [
        'name'            => $created->name,
        'hash_prefix'     => substr($created->password, 0, 4),
        'password_ok'     => Hash::check('long enough pw', $created->password),
        'verified'        => $created->email_verified_at !== null,
    ];

    $json = (new ParityBrowser($app))->request('POST', '/register', ['email' => 'json@example.com'] + $good, json: true);
    $out['json_success'] = $json;

    $loggedIn = new ParityBrowser($app);
    $loggedIn->request('POST', '/login', ['email' => 'taken@example.com', 'password' => 'whatever']);
    $out['register_page_when_logged_in'] = $loggedIn->request('GET', '/register');

    return $out;
};
