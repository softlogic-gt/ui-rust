<?php

// AuthenticatesUsers and ThrottlesLogins as the sidebar LoginController uses them.

require_once dirname(__DIR__) . '/lib.php';

return function ($app) {
    parity_boot($app);

    $password = 'correct horse battery';
    $user = parity_user('ana@example.com', $password);

    $out = [
        'hash_prefix' => substr($user->password, 0, 4),
        'password'    => $password,
        // The hash PHP made: the Rust port must log in with it.
        'hash'        => $user->password,
        'email'       => 'ana@example.com',
    ];

    $browser = new ParityBrowser($app);
    $out['screen'] = $browser->screen('/login');

    $ok = $browser->request('POST', '/login', ['email' => 'ana@example.com', 'password' => $password, 'remember' => '1'], referer: '/login');
    $out['success'] = $ok + ['home' => $browser->request('GET', '/home')['status']];
    $out['remember_cookie'] = (bool) array_filter(array_keys($browser->cookies), fn ($name) => str_starts_with($name, 'remember_web_'));

    $logout = $browser->request('POST', '/logout');
    $out['logout'] = $logout + ['home' => $browser->request('GET', '/home')['status']];

    $guest = new ParityBrowser($app);
    $guest->request('POST', '/login', ['email' => 'ana@example.com', 'password' => 'wrong', 'remember' => ''], referer: '/login');
    $out['failure'] = $guest->screen('/login');
    $out['failure_status'] = $guest->request('POST', '/login', ['email' => 'nobody@example.com', 'password' => 'wrong'], referer: '/login')['status'];
    $out['unknown_user'] = $guest->screen('/login');

    $out['missing_fields'] = (new ParityBrowser($app))->request('POST', '/login', [], json: true);

    $out['json_success'] = (new ParityBrowser($app))->request('POST', '/login', ['email' => 'ana@example.com', 'password' => $password], json: true);
    $out['json_failure'] = (new ParityBrowser($app))->request('POST', '/login', ['email' => 'ana@example.com', 'password' => 'wrong'], json: true);

    // Five failures, then the lockout.
    $attacker = new ParityBrowser($app);
    parity_user('bob@example.com', $password);
    $tries = [];
    for ($i = 1; $i <= 6; $i++) {
        $tries[] = $attacker->request('POST', '/login', ['email' => 'Bob@Example.com', 'password' => 'wrong'], json: true);
    }
    $out['throttle'] = $tries;
    $out['throttle_blocks_right_password'] = $attacker->request('POST', '/login', ['email' => 'bob@example.com', 'password' => $password], json: true);
    // Another address from the same IP is not locked out.
    $out['throttle_other_user'] = $attacker->request('POST', '/login', ['email' => 'ana@example.com', 'password' => $password], json: true)['status'];

    $out['guest_redirect'] = (new ParityBrowser($app))->request('GET', '/home')['location'];
    $loggedIn = new ParityBrowser($app);
    $loggedIn->request('POST', '/login', ['email' => 'ana@example.com', 'password' => $password]);
    $out['login_page_when_logged_in'] = $loggedIn->request('GET', '/login');

    return $out;
};
