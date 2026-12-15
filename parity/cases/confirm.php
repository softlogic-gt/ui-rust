<?php

// ConfirmsPasswords with the sidebar ConfirmPasswordController.

require_once dirname(__DIR__) . '/lib.php';

return function ($app) {
    parity_boot($app);
    parity_user('ana@example.com', 'the password');

    $out = ['guest_screen' => (new ParityBrowser($app))->request('GET', '/password/confirm')];

    $ana = new ParityBrowser($app);
    $ana->request('POST', '/login', ['email' => 'ana@example.com', 'password' => 'the password']);
    $out['screen'] = $ana->screen('/password/confirm');
    $out['empty'] = $ana->request('POST', '/password/confirm', [], json: true);
    $out['wrong'] = $ana->request('POST', '/password/confirm', ['password' => 'nope'], json: true);

    $ana->request('POST', '/password/confirm', ['password' => 'nope'], referer: '/password/confirm');
    $out['wrong_screen'] = $ana->screen('/password/confirm');

    $out['success'] = $ana->request('POST', '/password/confirm', ['password' => 'the password']);
    $out['json_success'] = $ana->request('POST', '/password/confirm', ['password' => 'the password'], json: true);
    $out['guest_post'] = (new ParityBrowser($app))->request('POST', '/password/confirm', ['password' => 'x'], json: true);

    return $out;
};
