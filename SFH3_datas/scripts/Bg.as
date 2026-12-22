package
{
   import flash.display.MovieClip;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol3514")]
   public dynamic class Bg extends MovieClip
   {
      
      public var usebox:MovieClip;
      
      public function Bg()
      {
         super();
         addFrameScript(0,this.frame1);
      }
      
      internal function frame1() : *
      {
         stop();
      }
   }
}

