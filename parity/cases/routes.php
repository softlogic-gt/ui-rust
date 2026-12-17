<?php

// What `Auth::routes(['verify' => true])` (AuthRouteMethods) registers, with each route's middleware.

require_once dirname(__DIR__) . '/lib.php';

use Illuminate\Support\Facades\Route;

return function ($app) {
    parity_boot($app);

    $routes = [];
    foreach (Route::getRoutes() as $route) {
        if (in_array($route->uri(), ['home', '/'], true)) {
            continue;
        }
        $routes[] = [
            'methods'    => array_values(array_diff($route->methods(), ['HEAD'])),
            'uri'        => '/' . ltrim($route->uri(), '/'),
            'name'       => $route->getName(),
            'middleware' => array_values(array_diff($route->gatherMiddleware(), ['web'])),
        ];
    }
    usort($routes, fn ($a, $b) => [$a['uri'], $a['methods']] <=> [$b['uri'], $b['methods']]);

    return $routes;
};
