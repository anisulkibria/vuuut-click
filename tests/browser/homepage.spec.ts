import {test,expect} from '@playwright/test';

test('public homepage has working sign-in, signup, section links and accessible responsive layouts',async({page})=>{
 const refused:string[]=[];page.on('requestfailed',r=>refused.push(r.url()));page.on('console',m=>{if(m.type()==='error')refused.push(m.text());});
 const outside:string[]=[];page.on('request',r=>{const u=new URL(r.url());if(u.protocol.startsWith('http')&&u.hostname!=='localhost'&&u.hostname!=='127.0.0.1')outside.push(r.url());});
 const response=await page.goto('/',{waitUntil:'networkidle'});
 expect(response?.status()).toBe(200);expect(response?.headers()['location']).toBeUndefined();
 await expect(page).toHaveURL(/\/$/);
 await expect(page.getByRole('heading',{level:1})).toHaveText('Analytics for your Vuuut site.');
 // The page promises not to send readers elsewhere; its typefaces come from here too.
 expect(await page.evaluate(()=>document.fonts.check('16px Outfit')&&document.fonts.check('40px Fraunces'))).toBe(true);
 expect(outside).toEqual([]);expect(refused).toEqual([]);
 const nav=page.locator('.lp-nav');
 await expect(nav.getByRole('link',{name:'Sign in',exact:true})).toHaveAttribute('href','/signin');
 await expect(nav.getByRole('link',{name:'Create a workspace',exact:true})).toHaveAttribute('href','/signup');
 const shot=page.locator('.ck-shot img');await expect(shot).toBeVisible();
 expect(await shot.evaluate((i:HTMLImageElement)=>i.complete?i.naturalWidth:0)).toBeGreaterThanOrEqual(1360);
 expect(await page.content()).not.toMatch(/\{\{\w+\}\}/);
 await page.screenshot({path:'test-results/homepage-desktop.png',fullPage:true});
 await page.getByRole('link',{name:'See what it shows'}).click();await expect(page).toHaveURL(/#what$/);
 await expect(page.locator('#what')).toBeInViewport();
 await nav.getByRole('link',{name:'Questions',exact:true}).click();await expect(page).toHaveURL(/#questions$/);
 await page.locator('summary').filter({hasText:'counted without a cookie'}).click();
 await expect(page.locator('details[open]')).toContainText('random key that changes every day');
 await nav.getByRole('link',{name:'Sign in',exact:true}).click();await expect(page).toHaveURL(/\/signin$/);
 await page.goto('/');
 for(const width of [768,390,320]) {
  await page.setViewportSize({width,height:900});
  expect(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth),`overflow at ${width}px`).toBe(true);
  await expect(nav.getByRole('link',{name:'Create a workspace',exact:true})).toBeVisible();
  if(width===390)await page.screenshot({path:'test-results/homepage-mobile.png',fullPage:true});
 }
 await page.setViewportSize({width:1440,height:1000});
 await page.emulateMedia({colorScheme:'dark',reducedMotion:'reduce'});
 await page.screenshot({path:'test-results/homepage-dark.png',fullPage:true});
 await page.locator('main').getByRole('link',{name:'Create a workspace'}).first().click();await expect(page).toHaveURL(/\/signup$/);
});
