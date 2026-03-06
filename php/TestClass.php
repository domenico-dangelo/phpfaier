<?php

// Test file for PHPCS with multiple issues

namespace TestPHPCS  {  // incorrect brace placement

use DateTime; use Exception;  // multiple statements on one line
use Some\Unused\ClassName; // unused import

class TestClass
{
public $prop1= "value1";  // missing spacing around =
protected $prop2 ='value2'; // inconsistent quotes
private $prop3=3; // missing space

function __construct() { // missing visibility keyword
$this->prop1="changed";$this->prop2 = 'changed2'; } // no line breaks, inconsistent spacing

public function sampleMethod($param1,$param2=10) { // missing spacing after comma
    if($param1>=$param2) {echo "Param1 is greater";} // multiple violations: spacing, braces, echo inline
else
    echo "Param1 is smaller"; // missing braces

for($i=0;$i<10;$i++){echo $i;} // spacing and braces violations

switch($param1) {case 1: echo "one"; break;default:echo "other";} // formatting issues

try{
throw new Exception("Test exception"); // missing space before brace
} catch(Exception $e){echo $e->getMessage();} // spacing and braces

return; // useless return in non-void context
}

public function anotherMethod()
{
$arr=[1,2,3,4]; // short array syntax, might trigger some sniffs if configured
foreach($arr as $val){echo $val;} // missing spaces, inline echo
}

public function methodWithLongLine()
{
$longString = "This is a very very very very very very very very very very very very very long string to test line length limits in PHPCS"; // exceeds typical line length
echo $longString;
}

} // end class

function globalFunction($x,$y) { // missing spacing, global function inside namespace
return $x+$y; // spacing issues
}  

$test = new TestClass();$test->sampleMethod(5,10); // multiple statements on one line
