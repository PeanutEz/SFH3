package
{
   public class Bullet_Line_Electric extends Bullet
   {
      
      private var line1Path:Array;
      
      private var line2Path:Array;
      
      private var line3Path:Array;
      
      private var alpha:Number = 1;
      
      public function Bullet_Line_Electric(_game:Game, _unit:Unit, _rotation:Number, _x:Number, _y:Number, _dist:Number, _gun:Stats_Guns, _extra:Object = null)
      {
         var i:uint = 0;
         super(_game,_unit,_rotation,_x,_y,_dist,_gun,false,_extra);
         for(i = 0; i < uint(maxDist / 10); i++)
         {
            x += xVel;
            y += yVel;
            if(hitObject = hitTestAll())
            {
               break;
            }
         }
         doHitEffect();
         curDist = Math.round(UT.getDist(ox,oy,x,y));
         var rMin:Number = -0.3;
         var rMax:Number = 0.3;
         this.line1Path = new Array();
         this.line1Path.push({
            "x":ox,
            "y":oy,
            "lift":UT.rand(rMin,rMax)
         });
         for(i = 0; i < curDist; i += 30)
         {
            this.line1Path.push({
               "x":ox + UT.xMoveToRot(rotation,i),
               "y":oy + UT.yMoveToRot(rotation,i),
               "lift":UT.rand(rMin,rMax)
            });
         }
         this.line1Path.push({
            "x":x,
            "y":y,
            "lift":UT.rand(rMin,rMax)
         });
         this.line2Path = new Array();
         this.line2Path.push({
            "x":ox,
            "y":oy,
            "lift":UT.rand(rMin,rMax)
         });
         for(i = 0; i < curDist; i += 30)
         {
            this.line2Path.push({
               "x":ox + UT.xMoveToRot(rotation,i),
               "y":oy + UT.yMoveToRot(rotation,i),
               "lift":UT.rand(rMin,rMax)
            });
         }
         this.line2Path.push({
            "x":x,
            "y":y,
            "lift":UT.rand(rMin,rMax)
         });
         this.line3Path = new Array();
         this.line3Path.push({
            "x":ox,
            "y":oy,
            "lift":UT.rand(rMin,rMax)
         });
         for(i = 0; i < curDist; i += 30)
         {
            this.line3Path.push({
               "x":ox + UT.xMoveToRot(rotation,i),
               "y":oy + UT.yMoveToRot(rotation,i),
               "lift":UT.rand(rMin,rMax)
            });
         }
         this.line3Path.push({
            "x":x,
            "y":y,
            "lift":UT.rand(rMin,rMax)
         });
         if(stats.params[0])
         {
            for(i = 0; i < this.line1Path.length; i++)
            {
               this.line1Path[i].x += this.line1Path[i].lift * 10;
               this.line1Path[i].y += this.line1Path[i].lift * 10;
               this.line2Path[i].x += this.line2Path[i].lift * 10;
               this.line2Path[i].y += this.line2Path[i].lift * 10;
               this.line3Path[i].x += this.line2Path[i].lift * 10;
               this.line3Path[i].y += this.line2Path[i].lift * 10;
            }
         }
         game.lineCont.graphics.lineStyle(stats.params[1],stats.params[2],stats.params[3] * this.alpha);
         for(i = 0; i < this.line1Path.length; i++)
         {
            if(i == 0)
            {
               game.lineCont.graphics.moveTo(this.line1Path[i].x,this.line1Path[i].y);
            }
            else
            {
               game.lineCont.graphics.lineTo(this.line1Path[i].x,this.line1Path[i].y);
            }
         }
         game.lineCont.graphics.lineStyle(stats.params[4],stats.params[5],stats.params[6] * this.alpha);
         for(i = 0; i < this.line2Path.length; i++)
         {
            if(i == 0)
            {
               game.lineCont.graphics.moveTo(this.line2Path[i].x,this.line2Path[i].y);
            }
            else
            {
               game.lineCont.graphics.lineTo(this.line2Path[i].x,this.line2Path[i].y);
            }
         }
         game.lineCont.graphics.lineStyle(stats.params[4],stats.params[5],stats.params[6] * this.alpha);
         for(i = 0; i < this.line3Path.length; i++)
         {
            if(i == 0)
            {
               game.lineCont.graphics.moveTo(this.line3Path[i].x,this.line3Path[i].y);
            }
            else
            {
               game.lineCont.graphics.lineTo(this.line3Path[i].x,this.line3Path[i].y);
            }
         }
      }
      
      public function EnterFrame() : void
      {
         var i:uint = 0;
         this.alpha -= 0.03;
         game.lineCont.graphics.lineStyle(stats.params[1],stats.params[2],stats.params[3] * this.alpha);
         for(i = 0; i < this.line1Path.length; i++)
         {
            this.line1Path[i].x += this.line1Path[i].lift;
            this.line1Path[i].y += this.line1Path[i].lift;
            if(i == 0)
            {
               game.lineCont.graphics.moveTo(this.line1Path[i].x,this.line1Path[i].y);
            }
            else
            {
               game.lineCont.graphics.lineTo(this.line1Path[i].x,this.line1Path[i].y);
            }
         }
         game.lineCont.graphics.lineStyle(stats.params[4],stats.params[5],stats.params[6] * this.alpha);
         for(i = 0; i < this.line2Path.length; i++)
         {
            this.line2Path[i].x += this.line2Path[i].lift;
            this.line2Path[i].y += this.line2Path[i].lift;
            if(i == 0)
            {
               game.lineCont.graphics.moveTo(this.line2Path[i].x,this.line2Path[i].y);
            }
            else
            {
               game.lineCont.graphics.lineTo(this.line2Path[i].x,this.line2Path[i].y);
            }
         }
         game.lineCont.graphics.lineStyle(stats.params[7],stats.params[8],stats.params[9] * this.alpha);
         for(i = 0; i < this.line3Path.length; i++)
         {
            this.line3Path[i].x += this.line3Path[i].lift;
            this.line3Path[i].y += this.line3Path[i].lift;
            if(i == 0)
            {
               game.lineCont.graphics.moveTo(this.line3Path[i].x,this.line3Path[i].y);
            }
            else
            {
               game.lineCont.graphics.lineTo(this.line3Path[i].x,this.line3Path[i].y);
            }
         }
         if(this.alpha <= 0)
         {
            removeMe();
         }
      }
   }
}

