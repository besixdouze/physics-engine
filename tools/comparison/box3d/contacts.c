// Times Box3D's contact stage on the blocks of tools/comparison/contacts/blocks.py.
//
// NOT engine code. Three ways, because Box3D keeps data from tick to tick and our engine keeps none
// (D-058):
// - pair-cold: the public function for one pair (b3CollideHulls and the like), called for every pair
//   of the file with an empty cache each time. This is the same work as ours.
// - pair-warm: the same with each pair's own cache kept, while the bodies move. Box3D then tries the
//   axis of the last call first.
// - stage-noreuse and stage: b3World_Step with the bodies put in their places before every step; the
//   time is the one of Box3D's own timer (b3Profile.collide). "stage" has the defaults, in which a pair
//   that moved by less than 5 cm since its last full test is not tested. "stage-noreuse" has the
//   reuse distance at 0; the cached axis cannot be switched off there.
//
// A box is a hull in Box3D: it has no function of its own for two boxes.
//
// Usage: contacts_box3d <file.blk>...    One line of CSV per measurement on stdout.

#include "box3d/box3d.h"
#include "box3d/collision.h"

#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#define PASSES 41
#define MAX_FRAMES 128

typedef struct Shape
{
	int kind;
	b3Sphere sphere;
	b3Capsule capsule;
	b3BoxHull box;
	const b3HullData* hull;
} Shape;

typedef struct Pair
{
	int a, b;
} Pair;

typedef struct Cache
{
	b3SATCache sat;
	b3SimplexCache simplex;
} Cache;

typedef struct Block
{
	int shapeCount, bodyCount, pairCount, frameCount;
	Shape* shapes;
	int* bodies;
	Pair* pairs;
	b3Transform* frames;
	int fewest, most, refused;
} Block;

typedef struct Seen
{
	double ms;
	int points, touching;
} Seen;

static void Fail( const char* message )
{
	fprintf( stderr, "contacts_box3d: %s\n", message );
	exit( 2 );
}

static void* Take( size_t count, size_t size )
{
	void* memory = calloc( count, size );
	if ( memory == NULL )
	{
		Fail( "no memory" );
	}
	return memory;
}

static void Read( FILE* file, void* to, size_t size, size_t count )
{
	if ( fread( to, size, count, file ) != count )
	{
		Fail( "the block file ends too early" );
	}
}

static Block ReadBlock( const char* path )
{
	FILE* file = fopen( path, "rb" );
	if ( file == NULL )
	{
		Fail( "the block file cannot be opened" );
	}
	char magic[4];
	uint32_t head[4];
	Read( file, magic, 1, 4 );
	if ( memcmp( magic, "BLK1", 4 ) != 0 )
	{
		Fail( "not a block file" );
	}
	Read( file, head, 4, 4 );
	Block block = { (int)head[0], (int)head[1], (int)head[2], (int)head[3] };
	if ( block.frameCount > MAX_FRAMES )
	{
		Fail( "too many frames" );
	}
	block.shapes = Take( block.shapeCount, sizeof( Shape ) );
	block.fewest = 1000;
	for ( int i = 0; i < block.shapeCount; ++i )
	{
		Shape* shape = block.shapes + i;
		uint32_t kind, count;
		float size[3];
		b3Vec3 points[256];
		Read( file, &kind, 4, 1 );
		Read( file, size, 4, 3 );
		Read( file, &count, 4, 1 );
		if ( count > 256 )
		{
			Fail( "too many points" );
		}
		Read( file, points, sizeof( b3Vec3 ), count );
		shape->kind = (int)kind;
		if ( kind == 0 )
		{
			shape->sphere = (b3Sphere){ { 0.0f, 0.0f, 0.0f }, size[0] };
		}
		else if ( kind == 1 )
		{
			shape->box = b3MakeBoxHull( size[0], size[1], size[2] );
			shape->hull = &shape->box.base;
		}
		else if ( kind == 2 )
		{
			shape->capsule = (b3Capsule){ { 0.0f, -size[0], 0.0f }, { 0.0f, size[0], 0.0f }, size[1] };
		}
		else
		{
			shape->hull = b3CreateHull( points, (int)count, (int)count );
			if ( shape->hull == NULL )
			{
				// Box3D takes a hull only with fewer than 255 corners, faces and half edges each
				// (src/hull.c, B3_HULL_LIMIT). The block is then not timed.
				block.refused += 1;
				continue;
			}
			block.fewest = shape->hull->vertexCount < block.fewest ? shape->hull->vertexCount : block.fewest;
			block.most = shape->hull->vertexCount > block.most ? shape->hull->vertexCount : block.most;
		}
	}
	block.bodies = Take( block.bodyCount, sizeof( int ) );
	Read( file, block.bodies, sizeof( int ), block.bodyCount );
	block.pairs = Take( block.pairCount, sizeof( Pair ) );
	Read( file, block.pairs, sizeof( Pair ), block.pairCount );
	size_t poses = (size_t)block.frameCount * (size_t)block.bodyCount;
	block.frames = Take( poses, sizeof( b3Transform ) );
	for ( size_t i = 0; i < poses; ++i )
	{
		float n[7];
		Read( file, n, 4, 7 );
		block.frames[i] = (b3Transform){ { n[0], n[1], n[2] }, { { n[3], n[4], n[5] }, n[6] } };
	}
	if ( fgetc( file ) != EOF )
	{
		Fail( "bytes left over in the block file" );
	}
	fclose( file );
	return block;
}

// Box3D's functions want the hull first, then the capsule, then the sphere.
static int Rank( int kind )
{
	return kind == 0 ? 0 : kind == 2 ? 1 : 2;
}

static int Collide( const Block* block, Pair pair, const b3Transform* poses, Cache* cache )
{
	const Shape* one = block->shapes + block->bodies[pair.a];
	const Shape* two = block->shapes + block->bodies[pair.b];
	b3Transform poseA = poses[pair.a], poseB = poses[pair.b];
	int rankA = Rank( one->kind ), rankB = Rank( two->kind );
	if ( rankA < rankB )
	{
		const Shape* shape = one;
		one = two;
		two = shape;
		b3Transform pose = poseA;
		poseA = poseB;
		poseB = pose;
		int rank = rankA;
		rankA = rankB;
		rankB = rank;
	}
	b3Transform relative = b3InvMulTransforms( poseA, poseB );
	b3LocalManifoldPoint points[32];
	b3LocalManifold manifold = { 0 };
	manifold.points = points;
	if ( rankA == 0 )
	{
		b3CollideSpheres( &manifold, 32, &one->sphere, &two->sphere, relative );
	}
	else if ( rankA == 1 && rankB == 0 )
	{
		b3CollideCapsuleAndSphere( &manifold, 32, &one->capsule, &two->sphere, relative );
	}
	else if ( rankA == 1 )
	{
		b3CollideCapsules( &manifold, 32, &one->capsule, &two->capsule, relative );
	}
	else if ( rankB == 0 )
	{
		b3CollideHullAndSphere( &manifold, 32, one->hull, &two->sphere, relative, &cache->simplex );
	}
	else if ( rankB == 1 )
	{
		b3CollideHullAndCapsule( &manifold, 32, one->hull, &two->capsule, relative, &cache->simplex );
	}
	else
	{
		b3CollideHulls( &manifold, 32, one->hull, two->hull, relative, &cache->sat );
	}
	return manifold.pointCount;
}

// One pass over the pairs. kept == NULL: every call gets an empty cache.
static Seen Pass( const Block* block, const Pair* pairs, int count, const b3Transform* poses, Cache* kept )
{
	Seen seen = { 0 };
	uint64_t start = b3GetTicks();
	for ( int i = 0; i < count; ++i )
	{
		Cache empty = { 0 };
		int n = Collide( block, pairs[i], poses, kept != NULL ? kept + i : &empty );
		seen.points += n;
		seen.touching += n > 0;
	}
	seen.ms = b3GetMilliseconds( start );
	return seen;
}

static int Smaller( const void* a, const void* b )
{
	double x = *(const double*)a, y = *(const double*)b;
	return ( x > y ) - ( x < y );
}

static void Line( const char* name, const char* mode, int pairs, int touching, int points, const char* reused, double* ms,
				  int count )
{
	qsort( ms, (size_t)count, sizeof( double ), Smaller );
	double mid = ms[count / 2];
	printf( "box3d-0.1.0,%s,%s,%d,%d,%d,%s,%d,%.3f,%.3f,%.3f,%.4f\n", name, mode, pairs, touching, points, reused, count, mid,
			ms[0], ms[count - 1], mid * 1e3 / pairs );
	fflush( stdout );
}

static void Stage( const Block* block, const char* name, bool reuse )
{
	b3WorldDef worldDef = b3DefaultWorldDef();
	worldDef.gravity = b3Vec3_zero;
	worldDef.workerCount = 1;
	worldDef.enableSleep = false;
	b3WorldId world = b3CreateWorld( &worldDef );
	if ( reuse == false )
	{
		b3World_SetContactRecycleDistance( world, 0.0f );
	}
	b3BodyId* bodies = Take( block->bodyCount, sizeof( b3BodyId ) );
	for ( int i = 0; i < block->bodyCount; ++i )
	{
		b3Transform pose = block->frames[i];
		b3BodyDef bodyDef = b3DefaultBodyDef();
		bodyDef.type = b3_dynamicBody;
		bodyDef.position = b3ToPos( pose.p );
		bodyDef.rotation = pose.q;
		bodies[i] = b3CreateBody( world, &bodyDef );
		b3ShapeDef shapeDef = b3DefaultShapeDef();
		const Shape* shape = block->shapes + block->bodies[i];
		if ( shape->kind == 0 )
		{
			b3CreateSphereShape( bodies[i], &shapeDef, &shape->sphere );
		}
		else if ( shape->kind == 2 )
		{
			b3CreateCapsuleShape( bodies[i], &shapeDef, &shape->capsule );
		}
		else
		{
			b3CreateHullShape( bodies[i], &shapeDef, shape->hull );
		}
	}
	double ms[MAX_FRAMES];
	int count = 0;
	long long reused = 0, awake = 0;
	for ( int tick = 0; tick < block->frameCount; ++tick )
	{
		const b3Transform* poses = block->frames + (size_t)tick * (size_t)block->bodyCount;
		for ( int i = 0; i < block->bodyCount; ++i )
		{
			b3Body_SetTransform( bodies[i], b3ToPos( poses[i].p ), poses[i].q );
			b3Body_SetLinearVelocity( bodies[i], b3Vec3_zero );
			b3Body_SetAngularVelocity( bodies[i], b3Vec3_zero );
		}
		b3World_Step( world, 1.0f / 60.0f, 4 );
		// The first ticks make the pairs and the memory.
		if ( tick >= 5 )
		{
			ms[count++] = b3World_GetProfile( world ).collide;
			b3Counters counters = b3World_GetCounters( world );
			reused += counters.recycledContactCount;
			awake += counters.awakeContactCount;
		}
	}
	b3Counters counters = b3World_GetCounters( world );
	int touching = 0;
	for ( int i = 0; i < B3_CONTACT_MANIFOLD_COUNT_BUCKETS; ++i )
	{
		touching += counters.manifoldCounts[i];
	}
	int points = 0;
	for ( int i = 0; i < block->bodyCount; ++i )
	{
		b3ContactData contacts[128];
		int n = b3Body_GetContactData( bodies[i], contacts, 128 );
		for ( int k = 0; k < n; ++k )
		{
			for ( int m = 0; m < contacts[k].manifoldCount; ++m )
			{
				points += contacts[k].manifolds[m].pointCount;
			}
		}
	}
	char share[32];
	snprintf( share, sizeof( share ), "%.1f%%", awake > 0 ? 100.0 * (double)reused / (double)awake : 0.0 );
	// Every contact is in the lists of both of its bodies.
	Line( name, reuse ? "stage" : "stage-noreuse", counters.contactCount, touching, points / 2, share, ms, count );
	free( bodies );
	b3DestroyWorld( world );
}

int main( int argc, char** argv )
{
	fprintf( stderr, "contact margin %g m\n", (double)B3_SPECULATIVE_DISTANCE );
	for ( int f = 1; f < argc; ++f )
	{
		Block block = ReadBlock( argv[f] );
		char name[256];
		const char* base = argv[f];
		for ( const char* p = argv[f]; *p != 0; ++p )
		{
			if ( *p == '/' || *p == '\\' )
			{
				base = p + 1;
			}
		}
		snprintf( name, sizeof( name ), "%s", base );
		char* end = strstr( name, ".blk" );
		if ( end != NULL )
		{
			*end = 0;
		}
		if ( block.refused > 0 )
		{
			printf( "box3d-0.1.0,%s,REFUSED: b3CreateHull takes %d of %d hulls\n", name, block.shapeCount - block.refused,
					block.shapeCount );
			continue;
		}
		if ( block.most > 0 )
		{
			fprintf( stderr, "%s: Box3D's hulls have %d to %d corners\n", name, block.fewest, block.most );
		}

		double ms[MAX_FRAMES];
		Seen seen = { 0 };
		// Frame 0 is the same in the slow and in the fast file: once is enough.
		if ( strstr( name, ".fast" ) == NULL )
		{
			for ( int i = 0; i < PASSES; ++i )
			{
				seen = Pass( &block, block.pairs, block.pairCount, block.frames, NULL );
				if ( i > 0 )
				{
					ms[i - 1] = seen.ms;
				}
			}
			Line( name, "pair-cold", block.pairCount, seen.touching, seen.points, "", ms, PASSES - 1 );

			// The same for the touching pairs alone.
			Pair* near = Take( block.pairCount, sizeof( Pair ) );
			int nearCount = 0;
			for ( int i = 0; i < block.pairCount; ++i )
			{
				if ( Pass( &block, block.pairs + i, 1, block.frames, NULL ).points > 0 )
				{
					near[nearCount++] = block.pairs[i];
				}
			}
			for ( int i = 0; i < PASSES; ++i )
			{
				seen = Pass( &block, near, nearCount, block.frames, NULL );
				if ( i > 0 )
				{
					ms[i - 1] = seen.ms;
				}
			}
			Line( name, "pair-cold-touching", nearCount, nearCount, seen.points, "", ms, PASSES - 1 );
			free( near );
		}

		Cache* kept = Take( block.pairCount, sizeof( Cache ) );
		int count = 0;
		for ( int frame = 0; frame < block.frameCount; ++frame )
		{
			const b3Transform* poses = block.frames + (size_t)frame * (size_t)block.bodyCount;
			seen = Pass( &block, block.pairs, block.pairCount, poses, kept );
			if ( frame >= 5 )
			{
				ms[count++] = seen.ms;
			}
		}
		Line( name, "pair-warm", block.pairCount, seen.touching, seen.points, "", ms, count );
		free( kept );

		Stage( &block, name, false );
		Stage( &block, name, true );
	}
	return 0;
}
